import { randomUUID } from "node:crypto";
import type { PinnedAnchor } from "@open-workspace/core/anchors";
import type { ExecutionContext } from "@open-workspace/core/context";
import {
  PROJECT_EVENTS,
  GOAL_ADVISOR_FINDING_KINDS,
  GOAL_ADVISOR_SEVERITIES,
  GOAL_ADVISOR_STATUSES,
  type GoalAdvisorFinding,
  type GoalAdvisorFindingKind,
  type GoalAdvisorSeverity,
  type GoalAdvisorStatus,
} from "@open-workspace/core/projects";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { Events } from "@open-workspace/server-core/events";
import type { ModelService } from "@open-workspace/server-core/models";
import { moduleMessages } from "@open-workspace/server-core/localization";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";
import { createDiscussionDigest } from "./project-digest.ts";
import { PROJECT_BRIEF_USE } from "./project-model.ts";
import {
  materializeGoalFinding,
  type ProjectsRepository,
  type StoredGoalAdvisorFinding,
} from "./project-repository.ts";
import type { ProjectsService } from "./project-service.ts";
import type { PoliciesService } from "./policy-service.ts";

const messages = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));
const ruleMessages = [
  ["projects.checks.pin", "projects.checks.pinHint"],
  ["projects.checks.discount", "projects.checks.discountHint"],
  ["projects.checks.amount", "projects.checks.amountHint"],
  ["projects.checks.terms", "projects.checks.termsHint"],
  ["projects.approval.alert", "projects.approval.next"],
  ["projects.approval.approved", "projects.approval.details"],
] as const;

// Keep the stored rule text stable for deduplication and auto-resolution across languages.
function forReader(row: StoredGoalAdvisorFinding, t: Awaited<ReturnType<typeof messages>>) {
  const finding = materializeGoalFinding(row);
  if (finding.sourcePath !== "rule") return finding;
  for (const [title, summary] of ruleMessages) {
    if (finding.title === english[title] && finding.summary === english[summary]) {
      return { ...finding, title: t(title), summary: t(summary) };
    }
  }
  return finding;
}


export interface GoalAdvisorServiceOptions {
  goalsRepository: ProjectsRepository;
  goalsService: ProjectsService;
  policyService: PoliciesService;
  models?: () => ModelService | undefined;
  capabilities?: () => CapabilityRegistry | undefined;
  events: Events;
  now?: () => number;
}

const ALLOWED_MODEL_FINDING_KINDS = new Set<GoalAdvisorFindingKind>([
  "counter_argument",
  "missing_input",
  "consistency_mismatch",
  "policy_breach",
]);

function tryParseAdvisorJson(raw: string): Record<string, unknown> | undefined {
  const trimmed = raw.trim();
  if (!trimmed) return undefined;
  const fenced = /```(?:json)?\s*([\s\S]*?)```/i.exec(trimmed);
  const candidate = fenced?.[1]?.trim() ?? trimmed;
  const start = candidate.indexOf("{");
  const end = candidate.lastIndexOf("}");
  if (start < 0 || end <= start) return undefined;
  try {
    const parsed = JSON.parse(candidate.slice(start, end + 1));
    return parsed && typeof parsed === "object" && !Array.isArray(parsed)
      ? (parsed as Record<string, unknown>)
      : undefined;
  } catch {
    return undefined;
  }
}

export interface RecordAdvisorFindingInput {
  projectId: string;
  kind: GoalAdvisorFindingKind;
  severity: GoalAdvisorSeverity;
  title: string;
  summary: string;
  anchors?: PinnedAnchor[];
  sourcePath?: "rule" | "model" | "attending_agent";
}

const DISCOUNT_RE = /(\d+(?:\.\d+)?)\s*%/g;
const NET_TERM_RE = /\b(net\s*\d+|payment\s+within\s+\d+\s+days|sla\s+\d+(?:\.\d+)?%?)\b/gi;
const AMOUNT_RE = /(?:\$|usd|rmb|cny|eur|¥|€)\s*(\d[\d,]*(?:\.\d+)?)/gi;

function extractNormalizedTerms(text: string): {
  percentages: number[];
  clauses: string[];
  amounts: number[];
} {
  const percentages: number[] = [];
  const clauses: string[] = [];
  const amounts: number[] = [];
  for (const m of text.matchAll(DISCOUNT_RE)) {
    const n = Number(m[1]);
    if (Number.isFinite(n)) percentages.push(n);
  }
  for (const m of text.matchAll(NET_TERM_RE)) {
    const clause = m[1]?.trim().toLowerCase().replace(/\s+/g, " ");
    if (clause) clauses.push(clause);
  }
  for (const m of text.matchAll(AMOUNT_RE)) {
    const n = Number(m[1]?.replace(/,/g, ""));
    if (Number.isFinite(n)) amounts.push(n);
  }
  return {
    percentages: [...new Set(percentages)],
    clauses: [...new Set(clauses)],
    amounts: [...new Set(amounts)],
  };
}

export function createGoalAdvisorService(options: GoalAdvisorServiceOptions) {
  const now = options.now ?? Date.now;
  const {
    goalsRepository,
    goalsService,
    policyService,
    events,
  } = options;

  async function recordAdvisorFinding(
    context: ExecutionContext,
    input: RecordAdvisorFindingInput,
  ): Promise<GoalAdvisorFinding> {
    if (!GOAL_ADVISOR_FINDING_KINDS.includes(input.kind)) {
      throw new WorkspaceError("invalid_input", `Unsupported advisor finding kind: ${String(input.kind)}`);
    }
    if (!GOAL_ADVISOR_SEVERITIES.includes(input.severity)) {
      throw new WorkspaceError("invalid_input", `Unsupported advisor severity: ${String(input.severity)}`);
    }
    const title = input.title?.trim();
    const summary = input.summary?.trim();
    if (!title || !summary) {
      throw new WorkspaceError("invalid_input", "Advisor finding title and summary are required.");
    }

    // Verify goal exists and caller has access (system & internal attending-agent hooks bypass membership check).
    if (context.actor.kind === "system") {
      const goal = await goalsRepository.getGoal(context.workspace, input.projectId);
      if (!goal) throw new WorkspaceError("not_found", `Project "${input.projectId}" was not found.`);
      if (goal.state !== "active") throw new WorkspaceError("precondition_failed", "Only an active project can be changed.");
    } else {
      await goalsService.requireGoalAccess(context, input.projectId, "collect");
    }

    // Deduplicate identical open findings so repeated runs stay clean.
    const existingOpen = context.actor.kind === "system"
      ? await goalsRepository.listFindings(context.workspace, input.projectId, "open")
      : await goalsService.visibleFindings(context, input.projectId, "open");
    const anchorsJson = JSON.stringify(input.anchors ?? []);
    const duplicate = existingOpen.find(f => f.kind === input.kind && f.title === title && f.anchorsJson === anchorsJson);
    if (duplicate) {
      return forReader(duplicate, await messages(context));
    }

    const at = now();
    const stored: StoredGoalAdvisorFinding = {
      id: randomUUID(),
      workspaceId: context.workspace,
      projectId: input.projectId,
      kind: input.kind,
      severity: input.severity,
      title,
      summary,
      anchorsJson,
      status: "open",
      sourcePath: input.sourcePath ?? "rule",
      resolvedBy: null,
      resolvedAt: null,
      createdAt: at,
      updatedAt: at,
    };
    await goalsRepository.insertFinding(stored);
    await events.publish(context, PROJECT_EVENTS.advisorFindingCreated, {
      projectId: input.projectId,
      findingId: stored.id,
      kind: stored.kind,
      severity: stored.severity,
      title: stored.title,
    }, { subject: input.projectId });
    return forReader(stored, await messages(context));
  }

  async function listFindings(
    context: ExecutionContext,
    projectId: string,
    status?: GoalAdvisorStatus,
  ): Promise<GoalAdvisorFinding[]> {
    await goalsService.requireGoalAccess(context, projectId, "read");
    if (status && !GOAL_ADVISOR_STATUSES.includes(status)) {
      throw new WorkspaceError("invalid_input", `Unsupported finding status: ${String(status)}`);
    }
    const rows = await goalsService.visibleFindings(context, projectId, status);
    const t = await messages(context);
    return rows.map(row => forReader(row, t));
  }

  async function updateFindingStatus(
    context: ExecutionContext,
    projectId: string,
    findingId: string,
    status: GoalAdvisorStatus,
  ): Promise<GoalAdvisorFinding> {
    await goalsService.requireGoalAccess(context, projectId, "collect");
    if (!GOAL_ADVISOR_STATUSES.includes(status)) {
      throw new WorkspaceError("invalid_input", `Unsupported finding status: ${String(status)}`);
    }
    const rows = await goalsService.visibleFindings(context, projectId);
    if (!rows.some(row => row.id === findingId)) {
      throw new WorkspaceError("not_found", "Finding unavailable in this project.");
    }
    const updated = await goalsRepository.updateFindingStatus(
      context.workspace,
      findingId,
      status,
      context.actor.id,
      now(),
    );
    if (!updated || updated.projectId !== projectId) {
      throw new WorkspaceError("not_found", `Advisor finding "${findingId}" was not found on this goal.`);
    }
    return forReader(updated, await messages(context));
  }

  async function runAdvisor(
    context: ExecutionContext,
    projectId: string,
  ): Promise<{ created: GoalAdvisorFinding[]; findings: GoalAdvisorFinding[]; usedModel: boolean }> {
    const { goal, participants } = await goalsService.requireGoalAccess(context, projectId, "collect");
    const [bindings, existingFindings] = await Promise.all([
      goalsService.readableBindings(context, goal.id),
      goalsService.visibleFindings(context, goal.id),
    ]);

    const created: GoalAdvisorFinding[] = [];
    const emit = async (finding: Omit<RecordAdvisorFindingInput, "projectId">) => {
      const before = await goalsService.visibleFindings(context, goal.id, "open");
      const already = before.find((f) => f.kind === finding.kind && f.title === finding.title);
      if (already) return;
      const saved = await recordAdvisorFinding(context, { ...finding, projectId: goal.id });
      created.push(saved);
    };
    const autoResolveRuleFinding = async (title: string) => {
      const stale = existingFindings.find(
        (f) => f.status === "open" && f.sourcePath === "rule" && f.title === title,
      );
      if (stale) {
        await goalsRepository.updateFindingStatus(context.workspace, stale.id, "resolved", context.actor.id, now());
      }
    };

    const primaryArtifact = bindings.find((b) => b.bindingRole === "primary_artifact");
    if (primaryArtifact && !primaryArtifact.pinnedRevision && primaryArtifact.pinnedNativeRevision === null) {
      await emit({
        kind: "missing_input",
        severity: "warning",
        title: english["projects.checks.pin"],
        summary: english["projects.checks.pinHint"],
        sourcePath: "rule",
      });
    } else if (primaryArtifact) {
      await autoResolveRuleFinding(english["projects.checks.pin"]);
    }

    const discussionTexts: Array<{ text: string; anchor?: PinnedAnchor }> = [];
    const artifactTexts = [goal.title, goal.summary ?? ""];

    for (const f of existingFindings) {
      if (f.kind === "attending_agent_recap") {
        let parsedAnchors: PinnedAnchor[] = [];
        try {
          parsedAnchors = JSON.parse(f.anchorsJson) as PinnedAnchor[];
        } catch {
          parsedAnchors = [];
        }
        discussionTexts.push({ text: `${f.title} ${f.summary}`, anchor: parsedAnchors[0] });
      }
    }

    const policiesInForce = await policyService
      .listPoliciesInForceForPort(context, {})
      .catch(() => []);


    const allTerms = extractNormalizedTerms(artifactTexts.join(" "));
    for (const pin of policiesInForce) {
      const fullPolicy = await policyService.getPolicy(context, pin.policyId).catch(() => undefined);
      const limits = fullPolicy?.policyLimits as Record<string, unknown> | undefined;
      if (!limits) continue;
      const maxDiscount = typeof limits.maxDiscountPct === "number" ? limits.maxDiscountPct : undefined;
      if (maxDiscount !== undefined && allTerms.percentages.some((pct) => pct > maxDiscount)) {
        await emit({
          kind: "policy_breach",
          severity: "high",
          title: english["projects.checks.discount"],
          summary: english["projects.checks.discountHint"],
          sourcePath: "rule",
        });
      }
      const maxAmount = typeof limits.maxAmount === "number" ? limits.maxAmount : undefined;
      if (maxAmount !== undefined && allTerms.amounts.some((amt) => amt > maxAmount)) {
        await emit({
          kind: "policy_breach",
          severity: "high",
          title: english["projects.checks.amount"],
          summary: english["projects.checks.amountHint"],
          sourcePath: "rule",
        });
      }
    }

    // Check whether meeting terms are reflected in the project summary.
    const artifactJoined = artifactTexts.join(" ").toLowerCase();
    const artifactTerms = extractNormalizedTerms(artifactJoined);
    const mismatchReasons: string[] = [];
    for (const disc of discussionTexts) {
      const discTerms = extractNormalizedTerms(disc.text);
      for (const clause of discTerms.clauses) {
        if (!artifactJoined.includes(clause)) {
          mismatchReasons.push(`"${clause}" was raised in discussion/evidence but is not reflected in the project summary`);
        }
      }
      for (const pct of discTerms.percentages) {
        if (artifactTerms.percentages.length > 0 && !artifactTerms.percentages.includes(pct)) {
          mismatchReasons.push(`Discussion cited ${pct}%, while the current options/artifact reference ${artifactTerms.percentages.join("%, ")}%`);
        }
      }
    }
    if (mismatchReasons.length > 0) {
      await emit({
        kind: "consistency_mismatch",
        severity: "high",
        title: english["projects.checks.terms"],
        summary: english["projects.checks.termsHint"],
        sourcePath: "rule",
      });
    }

    // Optional AI Advisor pass when an organization model is configured (ADR 0122):
    // produces at most 2 serious, non-duplicative executive insights grounded strictly in authorized goal facts.
    let usedModel = false;
    const modelSvc = options.models?.();
    if (modelSvc) {
      // A model finding is visible to the entire project. Keep personal source data out of its input.
      const currentOpenFindings = await goalsService.visibleFindings(context, goal.id, "open");
      const alreadyHasOpenModelFinding = currentOpenFindings.some((f) => f.sourcePath === "model");
      if (!alreadyHasOpenModelFinding) {
        const advisorPayload = {
          goal: {
            title: goal.title,
            summary: goal.summary ?? "",
            state: goal.state,
            deadlineAt: goal.deadlineAt !== null ? new Date(goal.deadlineAt).toISOString() : null,
            participantRoles: participants.map((p) => p.role),
          },
          openFindingCount: currentOpenFindings.length,
        };

        try {
          const response = await modelSvc.generate(
            {
              use: PROJECT_BRIEF_USE,
              authorize: async () => {
                await goalsService.requireGoalAccess(context, goal.id, "collect");
              },
              messages: [
                {
                  role: "system",
                  content:
                    "You are an project advisor for Open Workspace. " +
                    "Review the authorized JSON snapshot of a Project and produce 1 to 2 serious, concrete, non-redundant advisory findings (e.g. commercial/margin risk, post-approval governance remediation, legal/renewal exposure, or missing executive sign-off). " +
                    "Do NOT repeat any item already in existingOpenFindings. NEVER invent facts, numbers, or names not in the JSON. " +
                    "Match the language of the goal title/summary. " +
                    "Respond with strict JSON: {\"findings\":[{\"kind\":\"counter_argument\"|\"missing_input\"|\"consistency_mismatch\"|\"policy_breach\",\"severity\":\"info\"|\"warning\"|\"high\",\"title\":\"short crisp headline\",\"summary\":\"2-3 concrete sentences with actionable recommendation\"}]}",
                },
                {
                  role: "user",
                  content: JSON.stringify(advisorPayload),
                },
              ],
              maxOutputTokens: 700,
            },
            context,
          );
          const parsed = tryParseAdvisorJson(response.text);
          const rawFindings = Array.isArray(parsed?.findings) ? parsed.findings : [];
          for (const entry of rawFindings.slice(0, 2)) {
            if (!entry || typeof entry !== "object") continue;
            const rec = entry as Record<string, unknown>;
            const kind = ALLOWED_MODEL_FINDING_KINDS.has(rec.kind as GoalAdvisorFindingKind)
              ? (rec.kind as GoalAdvisorFindingKind)
              : "counter_argument";
            const severity = GOAL_ADVISOR_SEVERITIES.includes(rec.severity as GoalAdvisorSeverity)
              ? (rec.severity as GoalAdvisorSeverity)
              : "warning";
            const title = typeof rec.title === "string" ? rec.title.trim().slice(0, 140) : "";
            const summary = typeof rec.summary === "string" ? rec.summary.trim().slice(0, 1200) : "";
            if (!title || !summary) continue;
            await emit({
              kind,
              severity,
              title,
              summary,
              sourcePath: "model",
            });
            usedModel = true;
          }
        } catch {
          // Graceful degradation: deterministic rule findings already succeeded.
        }
      }
    }

    const allFindings = await listFindings(context, goal.id);
    return { created, findings: allFindings, usedModel };
  }

  return {
    digest: createDiscussionDigest(options),
    recordAdvisorFinding,
    listFindings,
    updateFindingStatus,
    runAdvisor,
  };
}

export type GoalAdvisorService = ReturnType<typeof createGoalAdvisorService>;
