import { createHash } from "node:crypto";
import type { IndexingState } from "@open-workspace/core/knowledge";
import type { NoticeView } from "@open-workspace/core/notification";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { ExecutionContext } from "@open-workspace/core/context";
import { agentCall } from "@open-workspace/server-core/agents";
import { adminReviewPages } from "@open-workspace/core/request";

// Routes are registered product destinations. Never interpolate model output, workspace names or arbitrary URLs.
const destinations = [
  { id: "notice", skill: "admin-notifications", page: adminReviewPages.notice, read: "notifications.notice.list", privilege: "",
    subject: /(?:\u516c\u544a|\u901a\u77e5\u5168\u5458|announcement|notice)/iu, action: /(?:\u53d1\u9001|\u53d1\u4e00|\u7fa4\u53d1|\u53d1\u5e03|\u53d1\u7ed9|\u901a\u77e5\u5168\u5458|send|broadcast|publish|post)/iu },
  { id: "suite", skill: "admin-setup", page: adminReviewPages.suite, read: "admin.featureSuites.list", privilege: "admin.settings.manage",
    subject: /(?:\u529f\u80fd\u5957\u4ef6|AI \u5957\u4ef6|feature suites?|AI suite)/iu, action: /(?:\u5173\u95ed|\u505c\u7528|\u7981\u7528|\u542f\u7528|\u5f00\u542f|disable|turn off|switch off|enable)/iu },
  { id: "service", skill: "admin-reporting", page: adminReviewPages.service, read: "workspace.module.list", privilege: "workspace.services.manage",
    subject: /(?:\u4e91\u7aef\u786c\u76d8|\u670d\u52a1|\u5e94\u7528|\bdrive\b|service|app for|document tools|\u6587\u6863\u5de5\u5177)/iu, action: /(?:\u505c\u7528|\u7981\u7528|\u5173\u95ed|disable|turn off|switch off)/iu },
  { id: "domains", skill: "admin-groups", page: adminReviewPages.domains, read: "organization.trusteddomain.list", privilege: "organization.trusteddomains.manage",
    subject: /(?:\u53ef\u4fe1|\u53d7\u4fe1\u4efb|\u4fe1\u4efb|trusted).{0,10}(?:\u7f51\u57df|\u57df\u540d|domains?)/iu, action: /(?:\u534f\u4f5c|\u9650\u5236|\u5141\u8bb8|\u4ec5\u9650|\u5171\u4eab|restrict|only|limit|allow)/iu },
  { id: "transport", skill: "admin-sign-in", page: adminReviewPages.transport, read: "identity.transport.get", privilege: "identity.transport.read",
    subject: /(?:https|\u52a0\u5bc6\u8fde\u63a5|encrypted connections)/iu, action: /(?:\u5f3a\u5236|\u5fc5\u987b|\u4ec5\u5141\u8bb8|require|enforce|force|mandatory)/iu },
  { id: "account", skill: "admin-sign-in", page: "#/admin/identity", read: "admin.setting.list", privilege: "identity.apps.manage",
    subject: /(?:\u8d26\u53f7|\u8d26\u6237|\u767b\u5f55|sign.in|login|account)/iu, action: /(?:\u76ee\u5f55\u540c\u6b65|\u8bbe\u7f6e|\u7b56\u7565|directory sync|polic|settings)/iu },
  { id: "attention", skill: "admin-notifications", page: "#/admin/p/notifications.settings/attention", read: "notifications.attention.kinds", privilege: "notifications.attention.admin",
    subject: /(?:\u901a\u77e5|\u63d0\u9192|notifications?|alerts?)/iu, action: /(?:\u4f18\u5148\u7ea7|\u4f18\u5148\u987a\u5e8f|prioriti|priority|reorder|(?:\u63d0\u9ad8|\u8bbe\u4e3a|\u6539\u4e3a|\u63d0\u5347|raise|set).{0,10}p0\b)/iu },
  { id: "knowledge", skill: "admin-knowledge", page: "#/admin/knowledge", read: "admin.indexing.get", privilege: "admin.indexing.manage",
    subject: /(?:\u77e5\u8bc6|\u7d22\u5f15|knowledge|indexing|search index)/iu, action: /(?:\u63a5\u5165|\u68c0\u7d22|\u6536\u5f55|\u6765\u6e90|\u91cd\u5efa|connect|verify|rebuild|set up)/iu },
  { id: "ownership", skill: "admin-sign-in", page: "#/admin/p/organization.domains", read: "organization.domain.list", privilege: "organization.directory.manage",
    subject: /(?:\u81ea\u6709\u57df|\u81ea\u5df1\u7684\u57df\u540d|\u7f51\u57df\u5f52\u5c5e|\u57df\u540d\u5f52\u5c5e|\u57df\u540d\u6240\u6709\u6743|domain ownership|(?:our|my) (?:own )?domain)/iu, action: /(?:\u6838\u5bf9|\u9a8c\u8bc1|\u786e\u8ba4|verify|check|prove)/iu },
  { id: "scim", skill: "admin-sign-in", page: "#/admin/p/identity.scim", read: "admin.setting.list", privilege: "identity.scim.manage",
    subject: /scim/iu, action: /(?:\u63a5\u7ba1|\u90e8\u95e8\u6811|take over|department)/iu },
  { id: "certificate", skill: "admin-setup", page: "#/admin/p/console.https", read: "workspace.https.get", privilege: "deployment",
    subject: /(?:\u8bc1\u4e66|certificates?)/iu, action: /(?:https|\u7533\u8bf7|\u914d\u7f6e|issue|configure)/iu },
] as const;

export function personalReview(context: ExecutionContext) {
  return context.channel === "http" && context.actor.kind === "person" && !agentCall(context)
    && !context.setup && !context.flowStep && !context.taskId;
}

/** A personal preference or a comparison is not an instruction to change an organization. */
export function reviewExplanation(prompt: string) {
  if (/^(?:@|>|\x60)|[\r\n“”\u300c\u300d"]/u.test(prompt.trim())) return;
  if (/^(?:\u8bf7|\u5e2e\u6211|\u8bf7\u5e2e\u6211)?\u767b\u5f55(?:\u4e00\u4e0b)?(?:\u6211\u7684|\u4e2a\u4eba)?\u90ae\u7bb1[\u3002\uff01]?$/u.test(prompt.trim()) ||
    /^(?:please )?(?:log|sign) ?in(?:to| to)? my (?:email|mailbox|inbox)[.!]?$/iu.test(prompt.trim())) return "signIn";
  if (/https/iu.test(prompt) && /(?:\u5f3a\u5236|\u5fc5\u987b|requir|enforc)/iu.test(prompt) && /(?:\u98ce\u9669|\u5371\u9669|risks?|danger)/iu.test(prompt)) return "transport";
  if (/(?:\u6743\u9650|permission|access)/iu.test(prompt) && /(?:\u6536\u5f55|\u7d22\u5f15|indexed|indexing)/iu.test(prompt)
    && /(?:\u5224\u65ad|\u533a\u5206|\u4e3a\u4ec0\u4e48|how (?:do|can)|why)/iu.test(prompt)) return "indexHelp";
  if (/(?:\u6211\u7684\u901a\u77e5|\u4e2a\u4eba\u901a\u77e5|my notification|personal notification)/iu.test(prompt)
    && /(?:\u4f18\u5148\u7ea7|\u63d0\u9192\u8bbe\u7f6e|\u901a\u77e5\u8bbe\u7f6e|priorit|settings)/iu.test(prompt) && !/(?:\u6574\u4e2a\u7ec4\u7ec7|\u5168\u4f53|organization|everyone)/iu.test(prompt)) return "myNotifications";
  const personal = /(?:\u6211\u7684\u9996\u9875|\u4e2a\u4eba.{0,12}\u5feb\u6377\u65b9\u5f0f|\u6211\u7684\u4fa7\u8fb9\u680f|my (?:home|sidebar)|personal shortcut)/iu.test(prompt);
  const compare = /(?:\u533a\u522b|\u5dee\u522b|\u4e0d\u540c|difference|compare)/iu.test(prompt);
  const shortcut = /(?:\u5feb\u6377\u65b9\u5f0f|\u4fa7\u8fb9\u680f|\u4e91\u7aef\u786c\u76d8|\u5e94\u7528\u56fe\u6807|shortcut|sidebar|drive|app icon)/iu.test(prompt);
  if (personal && shortcut && /(?:\u79fb\u9664|\u9690\u85cf|\u5220\u6389|\u53d6\u6d88\u56fa\u5b9a|remove|unpin|hide)/iu.test(prompt)) return "shortcut";
  if (compare && /(?:\u9690\u85cf|hide|hiding)/iu.test(prompt) && /(?:\u505c\u7528|\u7981\u7528|disabl)/iu.test(prompt) && /(?:\u670d\u52a1|\u5e94\u7528|\u6587\u6863\u5de5\u5177|service|app)/iu.test(prompt)) return "shortcut";
  if (compare && /(?:\u7d27\u6025|urgent)/iu.test(prompt) && /(?:\u516c\u544a|notice|announcement)/iu.test(prompt)) return "urgency";
}

/** A scope question or an explicit request for a general explanation needs no workspace reads. */
export function adminDiscussion(prompt: string) {
  if (/^(?:@|>|\x60)|[\r\n“”\u300c\u300d"]/u.test(prompt.trim())) return;
  const topic = destinations.some(item => item.subject.test(prompt))
    || /(?:\u5916\u90e8\u534f\u4f5c|AI\s*\u529f\u80fd|\u6743\u9650\u8303\u56f4|external collaboration|AI features?|full.text index)/iu.test(prompt);
  if (!topic) return;
  if (/(?:\u5148\u95ee|\u95ee\u6e05|\u5148\u6f84\u6e05|\u5148\u786e\u8ba4\u8303\u56f4|\u9700\u8981.{0,8}\u54ea\u4e9b\u8303\u56f4|\b(?:ask (?:me |us )?(?:which|what|who|whether)|clarify|clarification)\b)/iu.test(prompt)) return "clarify";
  const general = /(?:\u89e3\u91ca|\u533a\u522b|\u4ec0\u4e48\u662f|\u8bf4\u660e|explain|difference|what is)/iu.test(prompt);
  const noLookup = /(?:\u4e0d\u8981|\u4e0d\u7528|\u65e0\u9700|\u8bf7\u52ff|\u522b)(?:\u67e5\u8be2|\u641c\u7d22|\u67e5\u9605|\u8bfb\u53d6)|(?:do not|don['’]t|without) (?:look|read|search|check|query|access)/iu.test(prompt);
  if (general && noLookup) return "explain";
}

export function adminReview(prompt: string) {
  if (reviewExplanation(prompt) || adminDiscussion(prompt)) return;
  if (/^(?:show|check|view) (?:the )?(?:search )?index(?:ing)? status[.?]?$/iu.test(prompt.trim())) return destinations.find(item => item.id === "knowledge");
  if (/^(?:@|>|\x60)|[\r\n]|[\u201c\u201d\u300c\u300d"]|(?:\u4e0d\u8981|\u522b\u53d1|\u4e0d\u7528|\u53d6\u6d88|\u5047\u8bbe|\u5982\u679c|\u4e3e\u4f8b|\u793a\u4f8b|\u5e2e\u6211\u5199|\u5e2e\u6211\u8d77\u8349|\u6211\u7684\u9996\u9875|\u6211\u7684\u901a\u77e5|\u4e2a\u4eba\u901a\u77e5|\b(?:status|do not|don[’']t|never|not|cancel|draft|write|example|if|my home|my notifications)\b)/iu.test(prompt.trim())) return;
  if (/(?:\u8bf7\u52ff|\u522b\u518d|\u522b\u505c|\u522b\u5173|\u522b\u7981|\u522b\u91cd\u5efa|\u522b\u4fee\u6539|\u522b\u6539|\u522b\u5f3a\u5236|\u6682\u4e0d|\u4e0d\u60f3|\u4e0d\u5e94|\u4e0d\u8bb8|\u7981\u6b62\u53d1\u9001|\u65e0\u9700|\u4e0d\u5141\u8bb8|\u4e0d\u7528)/u.test(prompt)) return;
  if (/^(?:\u8bf7|\u5e2e\u6211)?(?:\u67e5(?:\u4e00\u4e0b|\u770b)?|\u68c0\u67e5|\u663e\u793a)(?:\u77e5\u8bc6\u5e93?|\u641c\u7d22)?\u7d22\u5f15\u72b6\u6001[\u3002\uff1f]?$/u.test(prompt.trim())) return destinations.find(item => item.id === "knowledge");
  const matches = destinations.filter(item => item.subject.test(prompt) && item.action.test(prompt));
  if (matches.length !== 1) return;
  return matches[0];
}

/** Only hints registered by the destination. No raw prompt text crosses into navigation. */
export function reviewFocus(destination: string, prompt: string) {
  if (destination === "suite" && /(?:\bAI|\u4eba\u5de5\u667a\u80fd)/iu.test(prompt)) return "ai";
  if (destination !== "service") return;
  const office = /(?:\u6587\u6863\u5de5\u5177|document tools)/iu.test(prompt);
  const files = /(?:\u4e91\u7aef\u786c\u76d8|\bdrive\b)/iu.test(prompt);
  if (office !== files) return office ? "office" : "files";
}

/** Only a comparison token leaves the server. A difference cannot prove who changed a setting or why. */
export async function reviewRevision(registry: CapabilityRegistry, context: ExecutionContext, destination: string, focus?: string) {
  const token = (value: unknown) => createHash("sha256").update(JSON.stringify([context.workspace, context.actor.id, destination, value])).digest("hex");
  switch (destination) {
    case "notice": {
      const { notices } = await registry.execute("notifications.notice.list", { limit: 100 }, context) as { notices: NoticeView[] };
      return token(notices.filter(entry => entry.author.id === context.actor.id).map(entry => [entry.id, entry.state, entry.recipients]));
    }
    case "certificate": {
      const state = await registry.execute("workspace.https.get", {}, context) as { version: number };
      if (typeof state.version === "number") return token(state.version);
      break;
    }
    case "ownership": {
      const domains = await registry.execute("organization.domain.list", {}, context) as { domain: string; verifiedAt?: number }[];
      return token(domains.map(item => [item.domain, item.verifiedAt]).sort());
    }
    case "service": {
      const services = await registry.execute("workspace.module.list", {}, context) as { id: string; on?: boolean; state: string }[];
      const items = services.filter(item => !focus || item.id === focus);
      if (items.length) return token(items.map(item => [item.id, item.on, item.state]).sort());
      break;
    }
    case "suite": {
      const state = await registry.execute("admin.featureSuites.list", {}, context) as { workspace: string; revision?: string };
      if (state.workspace === context.workspace && state.revision) return token(state.revision);
      break;
    }
    case "transport": {
      const { required } = await registry.execute("identity.transport.get", {}, context) as { required: boolean };
      if (typeof required === "boolean") return token(required);
      break;
    }
    case "knowledge": {
      // The default source only. A folder or a passage is never inferred from a conversation.
      const source = await registry.execute("admin.indexing.get", { module: "drive" }, context) as IndexingState;
      if (typeof source.version === "number") return token([source.version, source.effective]);
      break;
    }
    case "account":
    case "scim":
    case "domains":
    case "attention": {
      const prefix = destination === "account" ? "identity." : destination === "scim" ? "identity.scim."
        : destination === "domains" ? "organization.trustedDomainsOnly" : "notifications.attention.";
      const setting = await registry.execute("admin.setting.list", { scope: "organization" }, context) as { key: string; own?: { version: number } }[];
      const versions = setting.filter(entry => entry.key.startsWith(prefix)).map(entry => [entry.key, entry.own?.version ?? 0]).sort();
      if (!versions.length) return;
      if (destination !== "domains") return token(versions);
      const domains = await registry.execute("organization.trusteddomain.list", {}, context) as { revision?: string };
      if (domains.revision) return token([domains.revision, versions]);
      break;
    }
  }
}

/** Even an unrelated or ambiguous turn with access to the generic setting tool cannot submit these changes. */
export function requiresAdminPage(capability: string, input: unknown) {
  if (["notifications.notice.send", "admin.featureSuites.set", "workspace.module.turn", "knowledge.search.rebuild", "admin.indexing.change",
    "organization.trusteddomain.add", "organization.trusteddomain.remove", "organization.domain.add", "organization.domain.verify",
    "organization.domain.remove", "workspace.https.configure", "workspace.https.issue", "workspace.https.enroll", "workspace.https.disable"].includes(capability)) return true;
  if (capability !== "admin.setting.change") return false;
  const key = (input as { key?: unknown } | null)?.key;
  return typeof key === "string" && (key.startsWith("identity.") || key.startsWith("notifications.attention.") ||
    ["organization.trustedDomainsOnly", "workspace.servicesOff"].includes(key));
}
