import { Ajv } from "ajv";
import {
  approvalFieldTypes, approvalFormFieldsOf, MAX_APPROVAL_CHAIN_DEPTH, normalizeSpecialCases, validateApprovalFormStructure,
  type ApprovalChainNode, type ApprovalConditionExpr, type ApprovalDesign, type ApprovalDesignIssue, type ApprovalDesignReview,
} from "@open-workspace/core/approvals";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import { moduleMessages } from "@open-workspace/server-core/localization";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

const messages = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));
const text = { type: "string", minLength: 1 };
const names = { type: "array", items: text, uniqueItems: true };
const positive = { type: "integer", minimum: 1 };
const object = { type: "object" };
const node = { $ref: "#/definitions/node" };
const path = { type: "array", items: node };
const expr = { $ref: "#/definitions/condition" };
const targetKinds = ["manager", "manager_chain", "users", "department_head", "department_heads", "organization_head", "group", "role", "template_admins"];
export const designRules = {
  fields: approvalFieldTypes,
  targets: targetKinds, operators: ["eq", "neq", "gt", "gte", "lt", "lte", "contains", "in"],
  stops: ["levels", "until_title_or_role", "until_department_level", "until_approval_limit"],
  modes: { all: "All must approve. One decline ends the request.", any_one: "The first decision ends this step, including a decline." },
  branches: "Try branches in order. Only the first match runs. Otherwise run defaultSteps, then continue with the next node.",
  manager: "A single approval by the requester's Nth supervisor. Level 1 is the direct manager. Use level 2 for one additional approval after level 1. A department head is a different role.",
  manager_chain: "Walk every supervisor from the requester up to the stop rule. Do not repeat a preceding manager step.",
  department_heads: "At least two department IDs and two distinct eligible reviewers. Selecting a parent never adds its children.",
  revision: "Read updatedAt as expectedRevision. Draft changes are private to template managers until explicitly published.",
};
export const planExample = {
  design: {
    name: "Time off",
    formSchema: { fields: [{ id: "days", type: "number", label: "Days", required: true }] },
    chainSpec: { nodes: [
      { id: "first", kind: "step", label: "Manager", mode: "all", target: { kind: "manager", level: 1 } },
      { id: "duration", kind: "branch", label: "Duration", defaultSteps: [], branches: [{
        id: "long", label: "Extended", when: { kind: "leaf", field: "days", op: "gt", value: 3 },
        steps: [{ id: "next", kind: "step", label: "Second level", mode: "all", target: { kind: "manager", level: 2 } }],
      }] },
    ] },
  },
  samples: [{ days: 2 }, { days: 3 }, { days: 4 }],
} satisfies { design: ApprovalDesign; samples: Record<string, unknown>[] };

const schema = {
  type: "object", required: ["nodes"], properties: { nodes: path, showUpcomingProgress: { type: "boolean" }, copyToUserIds: names, copyToRoleIds: names },
  definitions: {
    condition: { type: "object", required: ["kind"], properties: {
      kind: { enum: ["leaf", "and", "or", "not"] }, condition: expr, conditions: { type: "array", items: expr, minItems: 1 },
      op: { enum: designRules.operators }, field: text, value: {},
    }, allOf: [
      { if: { properties: { kind: { const: "leaf" } } }, then: { required: ["field", "op", "value"] } },
      { if: { properties: { kind: { const: "not" } } }, then: { required: ["condition"] } },
      { if: { properties: { kind: { enum: ["or", "and"] } } }, then: { required: ["conditions"] } },
    ] },
    node: { type: "object", required: ["id", "kind"], properties: {
      id: text, kind: { enum: ["step", "branch"] }, label: { type: "string" },
      mode: { enum: ["all", "any_one"] }, timeoutHours: positive,
      target: { type: "object", required: ["kind"], properties: {
        kind: { enum: targetKinds }, departmentId: text, departmentIds: names, userIds: names, groupId: text,
        roleId: text, level: positive, walkToDepth: { type: "integer", minimum: 0 },
        stopRule: { type: "object", required: ["kind"], properties: {
          kind: { enum: designRules.stops }, title: { type: "string" }, roleId: text, roleIds: names, maxLevels: positive,
          targetDepth: { type: "integer", minimum: 0 }, source: { enum: ["manager_chain", "role_holders"] },
        } },
      }, allOf: [
        { if: { properties: { kind: { const: "users" } } }, then: { required: ["userIds"] } },
        { if: { properties: { kind: { const: "department_heads" } } }, then: { required: ["departmentIds"] } },
        { if: { properties: { kind: { const: "manager_chain" } } }, then: { required: ["stopRule"] } },
      ] },
      branches: { type: "array", minItems: 1, items: { type: "object", required: ["id", "when", "steps"],
        properties: { id: text, when: expr, steps: path } } }, defaultSteps: path,
    }, if: { properties: { kind: { const: "step" } } }, then: { required: ["target", "mode", "label"] }, else: { required: ["branches", "defaultSteps"] } },
  },
};
const ajv = new Ajv({ strict: false });
const validChain = ajv.compile(schema);
export const validNode = (value: unknown) => validChain({ nodes: [value] });
export const chainContract = schema;
const validDesign = ajv.compile<ApprovalDesign>({
  type: "object", required: ["name", "formSchema", "chainSpec"], properties: {
    name: { type: "string" }, formSchema: { type: "object", properties: {
      fields: { type: "array", items: { type: "object", required: ["id", "type", "label"], properties: {
        id: text, type: { enum: approvalFieldTypes }, label: { type: "string" }, required: { type: "boolean" },
        options: { type: "array", items: { anyOf: [{ type: "string" }, { type: "object", required: ["label"], properties: { label: text } }] } },
      } } }, questions: { type: "array", items: object }, sections: { type: "array", items: object },
    } }, chainSpec: object, specialCases: { type: "object", properties: {
      approverIsSubmitter: { enum: ["skip", "escalate_next_level"] }, duplicateApprover: { enum: ["auto_pass", "require_each", "ask_again"] },
      noApproverFound: { enum: ["escalate_department_tree", "route_to_template_admins", "stop_with_reason"] },
      timeouts: { type: "object", properties: { remindAfterHours: { type: "number", exclusiveMinimum: 0 }, escalateAfterHours: { type: "number", exclusiveMinimum: 0 }, action: { enum: ["escalate_next_level", "reassign_template_admins", "escalate_template_admins", "expire"] } } },
      awayDelegate: { type: "object", properties: { enabled: { type: "boolean" }, checkCalendarOoo: { type: "boolean" } } },
      separationOfDuties: { type: "object", properties: { enforceRoleConflicts: { type: "boolean" }, blockSubmitterAsApprover: { const: true } } },
    } },
    submitterAudience: { type: "object", required: ["kind"], properties: { kind: { enum: ["everyone", "users", "departments", "groups", "roles"] }, ids: names } },
    departmentOverrides: { type: "array", items: { type: "object", required: ["departmentId"], properties: { departmentId: text, includeDescendants: { type: "boolean" }, chainSpec: object, copyToUserIds: names, specialCases: object } } },
  },
});

export async function inspectDesign(context: ExecutionContext, design: ApprovalDesign) {
  const t = await messages(context);
  const issues: ApprovalDesignIssue[] = [];
  const samples: ApprovalDesignReview["samples"] = [];
  function add(code: string, nodeId?: string, warning = false) {
    const key = ("approvals.design." + code) as keyof typeof english;
    issues.push({ code, nodeId, severity: warning ? "warning" : "error", message: t(key) });
  }
  if (!validDesign(design)) throw new WorkspaceError("invalid_input", t("approvals.design.structure"));
  const fields = approvalFormFieldsOf(design.formSchema);
  const fieldIds = new Set(fields.map(field => field.id));
  if (design.formSchema.amountFieldId) fieldIds.add(design.formSchema.amountFieldId);
  const contextFields = ["amount", "currency", "$requesterId", "$requester.userId", "$requester.title", "$requester.costCenter", "$requester.departmentId", "$requester.departmentPath"];
  if (!design.name.trim()) add("name");
  if (!fields.length || fields.some(field => !field.label?.trim()) || fields.length !== new Set(fields.map(field => field.id)).size) add("fields");
  if (design.submitterAudience && design.submitterAudience.kind !== "everyone" && !design.submitterAudience.ids?.length) add("audience");
  const departments = new Set<string>();
  for (const override of design.departmentOverrides ?? []) {
    if (departments.has(override.departmentId)) add("override");
    departments.add(override.departmentId);
  }
  const { timeouts } = normalizeSpecialCases(design.specialCases);
  if (timeouts.escalateAfterHours <= timeouts.remindAfterHours) add("timing");
  for (const item of validateApprovalFormStructure(design.formSchema, (issue, params) => t(`approvals.structure.${issue}`, params))) issues.push({ code: "form", severity: "error", message: item.message });
  function condition(expr: ApprovalConditionExpr, id: string, depth: number) {
    if (depth > MAX_APPROVAL_CHAIN_DEPTH) return add("depth", id);
    if (expr.kind === "not") return condition(expr.condition, id, depth + 1);
    if (expr.kind !== "leaf") {
      for (const part of expr.conditions) condition(part, id, depth + 1);
      return;
    }
    if (!fieldIds.has(expr.field) && !contextFields.includes(expr.field)) add("field", id);
    const value = expr.value;
    const scalar = (item: unknown) => typeof item === "boolean" || typeof item === "number" || (typeof item === "string" && !!item.trim());
    if (expr.op === "in" ? !Array.isArray(value) || !value.length || !value.every(scalar) : !scalar(value)) return add("value", id);
    if (expr.field.startsWith("$") || samples.length >= 24) return;
    const options = fields.find(field => field.id === expr.field)?.options;
    const other = options?.map(option => typeof option === "string" ? option : option.label).find(label => label !== value);
    const choices = typeof value === "number" ? [value, value - 1, value + 1] :
      Array.isArray(value) ? value.slice(0, 2) : typeof value === "boolean" ? [value, !value] : other ? [value, other] : [value];
    for (const sample of choices) {
      if (samples.length < 24 && !samples.some(row => Object.hasOwn(row, expr.field) && row[expr.field] === sample)) {
        samples.push({ [expr.field]: sample });
      }
    }
  }
  function check(nodes: ApprovalChainNode[], seen: Set<string>, depth = 0) {
    if (depth > MAX_APPROVAL_CHAIN_DEPTH) return add("depth");
    let previous: string | undefined;
    for (const node of nodes) {
      if (seen.has(node.id)) add("duplicateId", node.id);
      seen.add(node.id);
      if (node.kind === "branch") {
        const predicates = new Set<string>();
        for (const branch of node.branches) {
          if (seen.has(branch.id)) add("duplicateId", node.id);
          seen.add(branch.id);
          if (!branch.steps.length) add("empty", node.id);
          const predicate = JSON.stringify(branch.when);
          if (predicates.has(predicate)) add("shadow", node.id, true);
          predicates.add(predicate);
          condition(branch.when, node.id, depth + 1);
          check(branch.steps, seen, depth + 1);
        }
        check(node.defaultSteps ?? [], seen, depth + 1);
        previous = undefined;
        continue;
      }
      const target = node.target;
      if (!node.label.trim() || (target.kind === "users" && !target.userIds?.length) ||
        (target.kind === "group" && !target.groupId) || (target.kind === "role" && !target.roleId)) add("reviewer", node.id);
      if (target.kind === "department_heads" && !(target.departmentIds?.length >= 2)) add("departments", node.id);
      if (target.kind === "manager_chain") {
        const stop = target.stopRule;
        if (!stop || (stop.kind === "levels" && !stop.maxLevels) ||
          (stop.kind === "until_title_or_role" && !stop.roleId && !stop.title?.trim() && !stop.untilDepartmentHead) ||
          (stop.kind === "until_department_level" && stop.targetDepth === undefined) ||
          (stop.kind === "until_approval_limit" && (!stop.source || !design.formSchema.amountFieldId))) add("stop", node.id);
      }
      const key = JSON.stringify(target);
      if (previous === key) add("repeat", node.id, true);
      previous = key;
    }
  }
  for (const chain of [design.chainSpec, ...(design.departmentOverrides ?? []).flatMap(o => o.chainSpec ? [o.chainSpec] : [])]) {
    if (!validChain(chain)) throw new WorkspaceError("invalid_input", t("approvals.design.structure") + " " + (validChain.errors?.[0].instancePath ?? ""));
    if (!chain.nodes.length) add("empty");
    check(chain.nodes, new Set());
  }
  return { issues, samples };
}
