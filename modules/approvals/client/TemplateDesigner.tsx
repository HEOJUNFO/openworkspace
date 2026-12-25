import { DepartmentPicker } from "@open-workspace/client-core/people/DepartmentPicker";
import { DesignTools, type Tool } from "./DesignTools";
import { RouteCanvas } from "./RouteCanvas";
import { PeoplePicker } from "@open-workspace/client-core/people/PeoplePicker";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { Button } from "@open-workspace/client-core/ui/Button";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { FALLBACK_CURRENCY } from "@open-workspace/core/localization";
import { defaultCurrency, displayMoney } from "@open-workspace/client-core/localization";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { errorText } from "@open-workspace/client-core/shell";
import { ArrowUp, ArrowDown, Archive, Check, Play, GitBranch, Sparkles, Layers, Plus, RefreshCw, Trash2 } from "@open-workspace/client-core/ui/icons";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import {
  approvalFormFieldsOf,
  asksForMoney,
  defaultSpecialCases,
  formInCurrency,
  normalizeSpecialCases,
  formQuestionTypes,
  normalizeFieldOptions,
  type ApprovalChainNode,
  type ApprovalSubmitterAudience,
  type ApprovalFieldType,
  type ApprovalDesignReview,
  type ApprovalFormField,
  type ApprovalFormSchema,
  type ApprovalSpecialCasesConfig,
  type ApprovalStarterTemplate,
  type ApprovalStepSpec,
  type ApprovalTargetSpec,
  type ApprovalTemplateVersionView,
  type ApprovalTemplateView,
  type DepartmentRouteOverride,
  type FormBranchTarget,
  type FormChoiceOption,
  type FormSection,
} from "@open-workspace/core/approvals";
import { readDraft, useApprovalScope, writeDraft } from "./drafts";
import { Condition, incompleteRoute, RouteTest, VersionCompare } from "./RouteConditions";
import { starterSchema, savedStarterText, starterChoice, starterText } from "@open-workspace/core/approval-starters";
import { localizeStarter } from "./starters";
import { approvalsApi, type DepartmentOption, type OrgRoleOption } from "./api";

interface TemplateDesignerProps {
  categories: import("@open-workspace/core/approvals").ApprovalCategory[];
  templates: ApprovalTemplateView[];
  starters: ApprovalStarterTemplate[];
  canManage: boolean;
  initialStarterSlug?: string;
  initialEditId?: string;
  onRefresh: () => void;
  onStartRequest: (templateId: string) => void;
}

const designerSections = ["basics", "fields", "chain", "specialCases", "reporting", "versions"] as const;

function DesignerWorkspace({ simple, hasVersions, children }: { simple: boolean; hasVersions: boolean; children: ReactNode }) {
  const t = useT();
  const editor = useRef<HTMLDivElement>(null);
  const [current, setCurrent] = useState<typeof designerSections[number]>("basics");
  function jumpTo(section: typeof designerSections[number]) {
    setCurrent(section);
    // Hash links would leave the editor and lose the draft.
    const target = editor.current?.querySelector<HTMLElement>(`[data-section="${section}"]`);
    target?.focus({ preventScroll: true });
    target?.scrollIntoView({ block: "start" });
  }

  return (
    <div className="ap-designer" data-simple={simple || undefined}>
      {!simple && <nav className="ap-designer-nav" aria-label={t("approvals.templates.heading")}>
        {designerSections.map((section) => (section !== "versions" || hasVersions) && (
          <button type="button" key={section} aria-current={current === section ? "location" : undefined}
            onClick={event => {
              event.currentTarget.scrollIntoView({ inline: "nearest", block: "nearest" });
              jumpTo(section);
            }}>
            {t(`approvals.designer.nav.${section}`)}
          </button>
        ))}
      </nav>}
      <div ref={editor} className="ap-form" style={{ gap: 16 }} onFocusCapture={event => {
        const section = event.target.closest<HTMLElement>("[data-section]")?.dataset.section;
        const active = designerSections.find(item => item === section);
        if (active) setCurrent(active);
      }}>
        {children}
      </div>
    </div>
  );
}

const FIELD_TYPES: readonly ApprovalFieldType[] = formQuestionTypes;

function ApproverPicker({ ids, onChange, submitters }: { ids: string[]; submitters?: boolean; onChange: (ids: string[]) => void }) {
  const t = useT();
  return <div className="ap-field">
    <PeoplePicker label={t("approvals.target.users")} placeholder={t(submitters ? "approvals.form.pickPerson" : "approvals.detail.pickApproverPlaceholder")}
      kinds={["person"]} exclude={ids}
      onPick={person => { if (!ids.includes(person.id)) onChange([...ids, person.id]); }}/>
    {ids.length === 0 ? !submitters && <p className="ap-muted">{t("approvals.designer.chooseUser")}</p>
      : <div className="ap-chip-row">{ids.map(id => <span className="ap-pill" key={id}>
          <PersonChip id={id} size={20}/>
          <IconButton icon={Trash2} size="sm" label={t("approvals.action.remove")} onClick={() => onChange(ids.filter(user => user !== id))}/>
        </span>)}</div>}
  </div>;
}

function encodeBranch(target?: FormBranchTarget): string {
  if (!target || target.kind === "continue") return "continue";
  if (target.kind === "submit") return "submit";
  return `goto:${target.sectionId}`;
}

function decodeBranch(val: string): FormBranchTarget {
  if (val === "submit") return { kind: "submit" };
  if (val.startsWith("goto:")) return { kind: "goto", sectionId: val.slice(5) };
  return { kind: "continue" };
}

/** What a saved draft began from, without what the organization's currency put in it, so that changing the currency drops no draft. */
function originOf(original: string) {
  const { formSchema, ...rest } = JSON.parse(original) as { formSchema: ApprovalFormSchema };
  const { defaultCurrency: _, ...form } = formSchema;
  return JSON.stringify({ ...rest, form: { ...form, fields: form.fields.map(field =>
    field.id === form.currencyFieldId ? { ...field, options: undefined } : field) } });
}

/**
 * An amount saved without a currency is in USD, on the screen and in its rules. What becomes a new template, a copy or a
 * draft from before organizations had a currency of their own, has to say so: the server would give it the organization's.
 */
function inUsdWhenNew<Draft extends { id: string; formSchema: ApprovalFormSchema }>(draft: Draft): Draft {
  return draft.id ? draft : { ...draft, formSchema: formInCurrency(draft.formSchema, FALLBACK_CURRENCY) };
}

function createEmptyDraft(t: ReturnType<typeof useT>) {
  return {
    id: "" as string,
    revision: undefined as number | undefined,
    name: "",
    slug: "",
    category: "general",
    description: "",
    scopeDepartmentId: "",
    submitterAudience: { kind: "everyone" } as ApprovalSubmitterAudience,
    formSchema: {
      fields: [
        { id: "title", label: t("approvals.draft.title"), type: "short_text", required: true },
        { id: "reason", label: t("approvals.draft.details"), type: "paragraph" },
      ],
    } as ApprovalFormSchema,
    chain: { showUpcomingProgress: true } as Omit<ApprovalTemplateView["chainSpec"], "nodes">,
    nodes: [
      { id: "step-1", kind: "step", label: t("approvals.draft.manager"), mode: "any_one", target: { kind: "manager", level: 1 } },
    ] as ApprovalChainNode[],
    specialCases: defaultSpecialCases(),
    departmentOverrides: [] as DepartmentRouteOverride[],
    reportingBaseFileId: "",
    reportingBaseTableId: "",
  };
}

export function TemplateDesigner({ categories, templates, starters: originals, canManage, initialStarterSlug, initialEditId, onRefresh, onStartRequest }: TemplateDesignerProps) {
  const t = useT();
  const locale = useLocale();
  function activeCategory(id: string) {
    const selected = categories.find(c => c.id === id);
    return selected?.mergedInto ?? (selected?.enabled ? id : categories.find(c => c.enabled)?.id ?? id);
  }
  const starters = useMemo(() => originals.map((item) => localizeStarter(item, locale)), [originals, locale]);

  const [groups, setGroups] = useState<{ id: string; name: string }[]>([]);
  const [departments, setDepartments] = useState<DepartmentOption[]>([]);
  const [roles, setRoles] = useState<OrgRoleOption[]>([]);
  const [advanced, setAdvanced] = useState(false);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(() => createEmptyDraft(t));
  const [release, setRelease] = useState<ApprovalTemplateView>();
  const [tool, setTool] = useState<Tool>();
  const [beforePlan, setBeforePlan] = useState<typeof draft>();
  const input = useMemo(() => ({
    id: draft.id || undefined, scopeDepartmentId: draft.scopeDepartmentId || null, expectedRevision: draft.revision,
    design: {
      name: draft.name, formSchema: draft.formSchema, chainSpec: { ...draft.chain, nodes: draft.nodes }, specialCases: draft.specialCases,
      departmentOverrides: draft.departmentOverrides, submitterAudience: draft.submitterAudience,
    },
  }), [draft]);
  const [versions, setVersions] = useState<ApprovalTemplateVersionView[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const scope = useApprovalScope();
  const [draftSource, setDraftSource] = useState("");
  const resumeKey = scope && draftSource && scope + ".template." + draftSource;
  const [draftError, setDraftError] = useState(false);
  const [restored, setRestored] = useState(false);
  const baseline = useRef("");
  const [hadMoney, setHadMoney] = useState(false);
  function begin(from: typeof draft, source: string, detailed: boolean) {
    const original = inUsdWhenNew(from);
    const key = scope && scope + ".template." + source;
    const saved = readDraft<{ original: string; draft: typeof draft; advanced: boolean }>(key);
    baseline.current = JSON.stringify(original);
    const current = saved && originOf(saved.original) === originOf(baseline.current) ? saved : undefined;
    const next = current ? inUsdWhenNew(current.draft) : original;
    setDraft(next);
    setHadMoney(asksForMoney(next.formSchema));
    setDraftSource(source);
    setAdvanced(current?.advanced ?? detailed);
    setRestored(!!current);
    setDraftError(false);
    routes.current.clear();
    setSelectNew(0);
    setBeforePlan(undefined);
    setEditing(true);
  }
  const changed = editing && JSON.stringify(draft) !== baseline.current;
  // The first amount of a form starts in the organization's currency, however it got there: by hand or from a plan.
  const needsCurrency = editing && !hadMoney && draft.formSchema.defaultCurrency === undefined && asksForMoney(draft.formSchema);
  useEffect(() => {
    if (needsCurrency) setDraft(prev => ({ ...prev, formSchema: formInCurrency(prev.formSchema, defaultCurrency()) }));
  }, [needsCurrency]);
  useEffect(() => {
    if (!editing) return;
    if (!changed) {
      writeDraft(resumeKey);
      setDraftError(false);
      return;
    }
    setNotice("");
    const ok = writeDraft(resumeKey, { original: baseline.current, draft, advanced });
    setDraftError(!ok);
    if (!ok) {
      const warn = (event: BeforeUnloadEvent) => { event.preventDefault(); event.returnValue = true; };
      window.addEventListener("beforeunload", warn);
      return () => window.removeEventListener("beforeunload", warn);
    }
  }, [editing, changed, draft, advanced, resumeKey]);
  const [openedStarter, setOpenedStarter] = useState("");

  useEffect(() => {
    void approvalsApi.listGroups().then(items => setGroups(items.filter(item => !item.policyOnly)));
    void Promise.all([approvalsApi.listDepartments(), approvalsApi.listOrgRoles()]).then(([d, r]) => {
      setDepartments(d.departments ?? []);
      setRoles(r.roles ?? []);
    });
  }, []);

  useEffect(() => {
    if (!initialStarterSlug || !canManage || openedStarter === initialStarterSlug) return;
    const starter = starters.find((s) => s.slug === initialStarterSlug);
    if (!starter) return;
    setOpenedStarter(initialStarterSlug);
    customizeStarter(starter);
  }, [initialStarterSlug, canManage, starters, openedStarter]);

  function customizeStarter(starter: ApprovalStarterTemplate) {
    setError("");
    setNotice("");
    begin({
      id: "", revision: undefined,
      name: starter.name,
      slug: templates.some(item => item.slug === starter.slug) ? "" : starter.slug,
      category: activeCategory(starter.category),
      description: starter.description,
      scopeDepartmentId: "",
      submitterAudience: { kind: "everyone" } as ApprovalSubmitterAudience,
      formSchema: structuredClone(starter.formSchema),
      chain: structuredClone(starter.chainSpec),
      nodes: structuredClone(starter.chainSpec.nodes),
      specialCases: structuredClone(starter.specialCases),
      departmentOverrides: [],
      reportingBaseFileId: "",
      reportingBaseTableId: "",
    }, "starter." + starter.slug, !starter.simple);
    setVersions([]);
  }

  useEffect(() => {
    if (!initialEditId || initialStarterSlug || !templates.length) return;
    const target = templates.find(template => template.id === initialEditId && template.canEdit);
    if (target) void openEdit(target);
    window.history.replaceState(null, "", "#/approvals/templates");
    window.dispatchEvent(new Event("hashchange"));
  }, [initialEditId, templates, initialStarterSlug]);

  async function openEdit(template: ApprovalTemplateView, copy = false) {
    setError("");
    setNotice("");
    begin({
      id: copy ? "" : template.id, revision: copy ? undefined : template.updatedAt,
      chain: structuredClone(template.chainSpec),
      name: copy ? t("approvals.routing.duplicate", { name: template.name }) : template.name,
      slug: copy ? "" : template.slug,
      category: template.category,
      description: template.description,
      submitterAudience: structuredClone(template.submitterAudience),
      scopeDepartmentId: template.scopeDepartmentId ?? "",
      formSchema: structuredClone(template.formSchema),
      nodes: structuredClone(template.chainSpec.nodes),
      specialCases: structuredClone(template.specialCases),
      departmentOverrides: structuredClone(template.departmentOverrides),
      reportingBaseFileId: template.reportingBaseFileId ?? "",
      reportingBaseTableId: template.reportingBaseTableId ?? "",
    }, (copy ? "copy." : "edit.") + template.id, !starters.find(item => item.slug === template.slug)?.simple || template.chainSpec.nodes.length !== 1);
    setVersions([]);
    if (copy) return;
    try {
      const full = await approvalsApi.getTemplate(template.id);
      setVersions(full.versions);
    } catch {
      setVersions([]);
    }
  }

  function openNew() {
    setError("");
    setNotice("");
    begin({ ...createEmptyDraft(t), category: activeCategory("general") }, "new", false);
    setVersions([]);
  }

  async function publishStarter(starter: ApprovalStarterTemplate) {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await approvalsApi.createTemplate({
        ...(!templates.some(item => item.slug === starter.slug) ? { slug: starter.slug } : {}),
        name: starter.name,
        description: starter.description,
        category: activeCategory(starter.category),
        formSchema: starter.formSchema,
        chainSpec: starter.chainSpec,
        specialCases: starter.specialCases,
        publish: true,
      });
      onRefresh();
      setNotice(t("approvals.templates.publishedNotice"));
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  }

  function changeOverride(index: number, patch: Partial<DepartmentRouteOverride>) {
    setDraft(prev => ({
      ...prev,
      departmentOverrides: prev.departmentOverrides.map((item, i) => i === index ? { ...item, ...patch } : item),
    }));
  }

  const needsApprovers = draft.departmentOverrides.some(item => item.chainSpec &&
    (!item.chainSpec.nodes.length || incompleteRoute(item.chainSpec.nodes, approvalFormFieldsOf(draft.formSchema)))) ||
    !draft.nodes.length || incompleteRoute(draft.nodes, approvalFormFieldsOf(draft.formSchema)) ||
    (draft.submitterAudience.kind !== "everyone" && !draft.submitterAudience.ids?.length);
  async function saveTemplate(publish: boolean) {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const payload = {
        name: draft.name.trim(),
        description: draft.description.trim(),
        category: draft.category.trim() || "general",
        formSchema: draft.formSchema,
        chainSpec: { ...draft.chain, nodes: draft.nodes },
        specialCases: draft.specialCases,
        timeoutConfig: draft.specialCases.timeouts,
        departmentOverrides: draft.departmentOverrides,
        submitterAudience: draft.submitterAudience,
        reportingBaseFileId: draft.reportingBaseFileId.trim() || null,
        reportingBaseTableId: draft.reportingBaseTableId.trim() || null,
        publish,
      };
      let next = draft;
      if (draft.id) {
        const updated = await approvalsApi.updateTemplate({ id: draft.id, expectedRevision: draft.revision, ...payload });
        next = { ...draft, revision: updated.updatedAt };
        setDraft(next);
        const full = await approvalsApi.getTemplate(updated.id);
        setVersions(full.versions);
      } else {
        const created = await approvalsApi.createTemplate({
          ...payload,
          ...(draft.slug.trim() ? { slug: draft.slug.trim() } : {}),
          scopeDepartmentId: draft.scopeDepartmentId || null,
        });
        next = { ...draft, id: created.id, slug: created.slug, revision: created.updatedAt };
        setDraft(next);
        const full = await approvalsApi.getTemplate(created.id);
        setVersions(full.versions);
      }
      setBeforePlan(undefined);
      baseline.current = JSON.stringify(next);
      writeDraft(resumeKey);
      setDraftSource("edit." + next.id);
      setRestored(false);
      setNotice(publish ? t("approvals.templates.publishedNotice") : t("approvals.templates.savedNotice"));
      onRefresh();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  }

  async function publishExisting(id: string, review: ApprovalDesignReview) {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      setRelease(undefined);
      if (!review.reviewKey) throw new Error(review.issues.map(item => item.message).join(" "));
      await approvalsApi.publishTemplate(id, review.revision, review.reviewKey);
      setNotice(t("approvals.templates.publishedNotice"));
      onRefresh();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  }

  async function archiveExisting(id: string) {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await approvalsApi.archiveTemplate(id);
      setNotice(t("approvals.templates.archivedNotice"));
      onRefresh();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  }

  async function syncReporting() {
    if (!draft.id || !draft.reportingBaseFileId.trim()) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const res = await approvalsApi.syncReporting({
        templateId: draft.id,
        baseFileId: draft.reportingBaseFileId.trim(),
        ...(draft.reportingBaseTableId.trim() ? { tableId: draft.reportingBaseTableId.trim() } : {}),
      });
      setDraft((prev) => ({ ...prev, reportingBaseTableId: res.tableId }));
      setNotice(t("approvals.templates.syncedNotice", { count: res.syncedCount }));
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  }

  function addSection() {
    setDraft((prev) => {
      const existing: FormSection[] = prev.formSchema.sections?.length
        ? prev.formSchema.sections
        : [{ id: "sec-1", title: t("approvals.designer.sectionDefault", { num: "1" }), order: 0, nextAction: { kind: "continue" } }];
      const newSec: FormSection = {
        id: `sec-${existing.length + 1}-${Date.now().toString(36).slice(-4)}`,
        title: t("approvals.designer.sectionDefault", { num: String(existing.length + 1) }),
        order: existing.length,
        nextAction: { kind: "submit" },
      };
      const updatedSections = existing.map((s, i) =>
        i === existing.length - 1 && s.nextAction.kind === "submit"
          ? { ...s, nextAction: { kind: "continue" as const } }
          : s,
      );
      const updatedFields = approvalFormFieldsOf(prev.formSchema).map((f) =>
        f.sectionId ? f : { ...f, sectionId: updatedSections[0].id },
      );
      return {
        ...prev,
        formSchema: {
          ...prev.formSchema,
          sections: [...updatedSections, newSec],
          fields: updatedFields,
        },
      };
    });
  }

  function updateSection(sectionId: string, patch: Partial<FormSection>) {
    setDraft((prev) => ({
      ...prev,
      formSchema: {
        ...prev.formSchema,
        sections: (prev.formSchema.sections ?? []).map((s) => (s.id === sectionId ? { ...s, ...patch } : s)),
      },
    }));
  }

  function removeSection(sectionId: string) {
    setDraft((prev) => {
      const list = prev.formSchema.sections ?? [];
      if (list.length <= 1) return prev;
      const remaining = list.filter((s) => s.id !== sectionId).map((s, i) => ({ ...s, order: i }));
      const fallbackId = remaining[0].id;
      return {
        ...prev,
        formSchema: {
          ...prev.formSchema,
          sections: remaining,
          fields: prev.formSchema.fields.map((f) => (f.sectionId === sectionId ? { ...f, sectionId: fallbackId } : f)),
        },
      };
    });
  }

  function addField() {
    const nextIdx = draft.formSchema.fields.length + 1;
    const defaultSec = draft.formSchema.sections?.[0]?.id;
    const field: ApprovalFormField = {
      id: `field_${nextIdx}`,
      label: t("approvals.draft.field", { index: nextIdx }),
      type: "short_answer",
      ...(defaultSec ? { sectionId: defaultSec } : {}),
    };
    setDraft((prev) => ({ ...prev, formSchema: { ...prev.formSchema, fields: [...prev.formSchema.fields, field] } }));
  }

  function updateField(idx: number, patch: Partial<ApprovalFormField>) {
    setDraft((prev) => ({
      ...prev,
      formSchema: {
        ...prev.formSchema,
        fields: prev.formSchema.fields.map((f, i) => (i === idx ? { ...f, ...patch } : f)),
      },
    }));
  }

  function changeFieldType(idx: number, field: ApprovalFormField, nextType: ApprovalFieldType) {
    const patch: Partial<ApprovalFormField> = { type: nextType };
    if ((nextType === "multiple_choice" || nextType === "checkboxes" || nextType === "dropdown" || nextType === "single_select" || nextType === "multi_select") && !field.options?.length) {
      patch.options = [{ id: "opt_1", label: t("approvals.draft.option", { index: 1 }) }, { id: "opt_2", label: t("approvals.draft.option", { index: 2 }) }];
    }
    if (nextType === "linear_scale" && field.scaleMin === undefined) {
      patch.scaleMin = 1;
      patch.scaleMax = 5;
    }
    if (nextType === "rating" && field.ratingMax === undefined) {
      patch.ratingMax = 5;
    }
    if ((nextType === "multiple_choice_grid" || nextType === "checkbox_grid") && !field.gridRows?.length) {
      patch.gridRows = [{ id: "row_1", label: t("approvals.draft.row", { index: 1 }) }];
      patch.gridColumns = [{ id: "col_1", label: t("approvals.draft.column", { index: 1 }) }, { id: "col_2", label: t("approvals.draft.column", { index: 2 }) }];
    }
    if (nextType === "line_items" && !field.columns?.length && !field.lineItemColumns?.length) {
      patch.columns = [
        { id: "description", label: t("approvals.draft.description"), type: "text", required: true },
        { id: "amount", label: t("approvals.draft.amount"), type: "currency", required: true },
      ];
      patch.sumColumnId = "amount";
    }
    updateField(idx, patch);
  }

  function removeField(idx: number) {
    setDraft((prev) => ({
      ...prev,
      formSchema: { ...prev.formSchema, fields: prev.formSchema.fields.filter((_, i) => i !== idx) },
    }));
  }

  function newStep(): ApprovalStepSpec {
    return {
      id: crypto.randomUUID(),
      kind: "step",
      label: t("approvals.draft.step"),
      mode: "any_one",
      target: { kind: "manager", level: 1 },
    };
  }

  const [selectNew, setSelectNew] = useState(0);

  const amountFields = draft.formSchema.fields.filter(field => field.type === "currency" || field.type === "number" ||
    field.type === "line_items" || field.id === draft.formSchema.amountFieldId);
  const amountField = draft.formSchema.amountFieldId;

  function managerChain(): ApprovalTargetSpec {
    return {
      kind: "manager_chain",
      stopRule: amountField
        ? { kind: "until_approval_limit", source: "manager_chain", currency: draft.formSchema.defaultCurrency || "USD" }
        : { kind: "levels", maxLevels: 2 },
    };
  }

  function makeNode(kind: ApprovalTargetSpec["kind"] | "branch"): ApprovalChainNode {
    if (kind !== "branch") {
      const target: ApprovalTargetSpec = kind === "manager_chain" ? managerChain() :
        kind === "department_heads" ? { kind, departmentIds: [] } : kind === "users" ? { kind, userIds: [] } :
        kind === "role" ? { kind, roleId: "" } : kind === "group" ? { kind, groupId: "" } : { kind };
      return { ...newStep(), label: t(`approvals.target.${kind}`), target, mode: kind === "department_heads" ? "all" : "any_one" };
    }
    return {
      id: crypto.randomUUID(),
      kind: "branch",
      label: t("approvals.draft.condition"),
      branches: [
        {
          id: crypto.randomUUID(),
          label: t("approvals.draft.branch"),
          when: amountField
            ? { kind: "leaf", field: amountField, op: "gt", value: "" }
            : { kind: "leaf", field: draft.formSchema.fields[0]?.id ?? "", op: "eq", value: "" },
          steps: [
            {
              id: crypto.randomUUID(),
              kind: "step",
              label: t("approvals.draft.escalated"),
              mode: "any_one",
              target: amountField ? managerChain() : { kind: "manager", level: 2 },
            },
          ],
        },
      ],
      defaultSteps: [],
    };
  }

  const routeFields = approvalFormFieldsOf(starterSchema(draft.slug, draft.formSchema, locale));
  const audience = draft.submitterAudience;
  const members = audience.kind === "groups" ? groups : audience.kind === "roles" ? roles : departments;
  function setAudience(submitterAudience: ApprovalSubmitterAudience) {
    setDraft({ ...draft, submitterAudience });
  }
  const first = draft.nodes[0];
  const second = draft.nodes[1];
  const single = first?.kind === "step" && draft.nodes.length === 1 ? first.target.kind : undefined;
  const preset = draft.nodes.length === 2 && first?.kind === "step" && first.target.kind === "manager" &&
    second?.kind === "step" && second.target.kind === "department_head" ? "sequence" :
    single && ["manager", "department_head", "users", "department_heads"].includes(single) ? single : "custom";
  const routes = useRef(new Map<string, ApprovalChainNode[]>());
  function chooseRoute(key: string) {
    routes.current.set(preset, draft.nodes);
    const saved = routes.current.get(key);
    if (saved) return setDraft({ ...draft, nodes: saved });
    const target: ApprovalTargetSpec = key === "users" ? { kind: "users", userIds: [] } :
      key === "department_heads" ? { kind: "department_heads", departmentIds: [] } :
      key === "department_head" ? { kind: "department_head" } : { kind: "manager", level: 1 };
    const nodes: ApprovalChainNode[] = [{
      id: crypto.randomUUID(), kind: "step", mode: target.kind === "department_heads" ? "all" : "any_one",
      label: t(`approvals.target.${target.kind}`), target,
    }];
    if (key === "sequence") nodes.push({
      id: crypto.randomUUID(), kind: "step", mode: "any_one", label: t("approvals.target.department_head"), target: { kind: "department_head" },
    });
    setDraft({ ...draft, nodes });
  }

  function localized(nodes: ApprovalChainNode[]): ApprovalChainNode[] {
    return nodes.map(node => node.kind === "step" ? {
      ...node, label: starterText(draft.slug, "node." + node.id, node.label, locale),
    } : {
      ...node, branches: node.branches.map(branch => ({ ...branch, steps: localized(branch.steps) })),
      defaultSteps: localized(node.defaultSteps),
    });
  }

  function renderRoute(nodes: ApprovalChainNode[], change: (nodes: ApprovalChainNode[]) => void): ReactNode {
    function replace(index: number, next: ApprovalChainNode) {
      change(nodes.map((node, i) => i === index ? next : node));
    }
    function updateTarget(index: number, target: ApprovalTargetSpec) {
      const node = nodes[index];
      if (node.kind !== "step") return;
      replace(index, { ...node, target, mode: target.kind === "department_heads" && node.target.kind !== target.kind ? "all" : node.mode });
    }
    return <div className="ap-route-tree">{nodes.map((node, idx) => {
      const label = node.label ? starterText(draft.slug, "node." + node.id, node.label, locale) : t("approvals.designer.branchTitle");
      if (node.kind === "branch") {
        return <div className="ap-step ap-branch" key={node.id}>
          <label className="ap-field"><span>{t("approvals.detail.stepLabel")}</span>
            <input value={label} onChange={e => replace(idx, { ...node, label: e.target.value })}/>
          </label>
          <p className="ap-help">{t("approvals.author.help.branch")}</p>
          {node.branches.map((branch, i) => {
            const patch = (value: Partial<typeof branch>) => replace(idx, {
              ...node, branches: node.branches.map((row, index) => i === index ? { ...row, ...value } : row),
            });
            return <div key={branch.id} className="ap-branch-path">
              <Condition fields={routeFields} expr={branch.when} change={when => patch({ when })}/>
              <div className="ap-step-head"><strong>{t("approvals.routing.then")}</strong>
                {node.branches.length > 1 && <IconButton icon={Trash2} size="sm" label={t("approvals.action.remove")}
                  onClick={() => replace(idx, { ...node, branches: node.branches.filter(item => item !== branch) })}/>}
              </div>
              <div className="ap-row">
                {node.branches.length > 1 && [-1, 1].map(offset => <IconButton key={offset} icon={offset < 0 ? ArrowUp : ArrowDown}
                  disabled={!node.branches[i + offset]} label={t(offset < 0 ? "approvals.routing.up" : "approvals.routing.down")}
                  onClick={() => {
                    const branches = [...node.branches];
                    branches.splice(i + offset, 0, ...branches.splice(i, 1));
                    replace(idx, { ...node, branches });
                  }}/>)}
                {branch.steps.map(step => <span className="ap-pill" key={step.id}>{step.label}</span>)}
              </div>
            </div>;
          })}
          <button type="button" className="ap-btn-inline" onClick={() => replace(idx, {
            ...node, branches: [...node.branches, {
              id: crypto.randomUUID(), label: t("approvals.draft.branch"),
              when: { kind: "leaf", field: routeFields[0]?.id ?? "", op: "eq", value: "" }, steps: [newStep()],
            }],
          })}><Plus size={16}/>{t("approvals.routing.another")}</button>
          <div className="ap-branch-path">
            <strong>{t("approvals.routing.otherwise")}</strong>
            {!node.defaultSteps.length && <span className="ap-muted">{t("approvals.routing.skip")}</span>}
            {node.defaultSteps.map(step => <span key={step.id} className="ap-pill">{step.label}</span>)}
          </div>
        </div>;
      }
      const selected = node.target;
      const multi = ["users", "department_heads", "group", "role"].includes(selected.kind);
      return <div className="ap-step ap-route-step" key={node.id}>
        {!advanced && <div className="ap-step-head"><strong>{label}</strong></div>}
        <div className="ap-route-settings">
          <div className="ap-row">
            {advanced && <label className="ap-field" style={{ flex: 1 }}>
              <span>{t("approvals.detail.stepLabel")}</span>
              <input value={label} onChange={event => replace(idx, { ...node, label: event.target.value })}/>
            </label>}
            {advanced && <>
            <label className="ap-field" style={{ flex: 1.2 }}>
              <span>{t("approvals.designer.targetKind")}</span>
              <SelectControl
                value={node.target.kind}
                onChange={(e) => {
                  const kind = e.target.value as ApprovalTargetSpec["kind"];
                  if (kind === "manager") updateTarget(idx, { kind: "manager", level: 1 });
                  else if (kind === "manager_chain") updateTarget(idx, managerChain());
                  else if (kind === "group") updateTarget(idx, { kind: "group", groupId: "" });
                  else if (kind === "organization_head") updateTarget(idx, { kind: "organization_head" });
                  else if (kind === "department_heads") updateTarget(idx, { kind, departmentIds: [] });
                  else if (kind === "department_head") updateTarget(idx, { kind: "department_head" });
                  else if (kind === "role") {
                    if (roles.length) updateTarget(idx, { kind: "role", roleId: roles[0].id });
                  } else if (kind === "template_admins") updateTarget(idx, { kind: "template_admins" });
                  else updateTarget(idx, { kind: "users", userIds: [] });
                }}
              >
                <option value="manager">{t("approvals.target.manager")}</option>
                <option value="users">{t("approvals.target.users")}</option>
                {advanced && <>
                <option value="department_heads">{t("approvals.target.department_heads")}</option>
                <option value="manager_chain">{t("approvals.target.manager_chain")}</option>
                {(departments.length > 0 || node.target.kind === "department_head") && <option value="department_head">{t("approvals.target.department_head")}</option>}
                <option value="group">{t("approvals.target.group")}</option>
                {(roles.length > 0 || node.target.kind === "role") && <option value="role">{t("approvals.target.role")}</option>}
                <option value="organization_head">{t("approvals.target.organization_head")}</option>
                <option value="template_admins">{t("approvals.target.template_admins")}</option></>}
              </SelectControl>
            </label>
            </>}
            {multi && <label className="ap-field" style={{ flex: 1 }}>
              <span>{t("approvals.designer.stepMode")}</span>
              <SelectControl value={node.mode} onChange={event => replace(idx, { ...node, mode: event.target.value as "any_one" | "all" })}>
                <option value="any_one">{t("approvals.mode.any_one")}</option>
                <option value="all">{t("approvals.mode.all")}</option>
              </SelectControl>
            </label>}
            {advanced && selected.kind === "manager" && <label className="ap-field">
              <span>{t("approvals.routing.level")}</span>
              <input type="number" min={1} max={10} value={selected.level ?? 1}
                onChange={event => updateTarget(idx, { ...selected, level: Math.max(1, Math.min(10, Number(event.target.value))) })}/>
            </label>}
          </div>
          {advanced && <p className="ap-help">{t(`approvals.author.help.${selected.kind}`)}</p>}
          {multi && <p className="ap-help">{t(`approvals.author.${node.mode}`)}</p>}
          {selected.kind === "department_heads" && <div className="ap-department-list">
            <DepartmentPicker items={departments} ids={selected.departmentIds} label={t("approvals.target.department_heads")}
              multiple minimumHeads={2} onChange={departmentIds => updateTarget(idx, { kind: "department_heads", departmentIds })}/>
            <small>{t("approvals.setup.departments")}</small>
          </div>}
          {selected.kind === "department_head" && <DepartmentPicker items={departments} ids={selected.departmentId ? [selected.departmentId] : []}
            label={t("approvals.target.department_head")} empty={t("approvals.author.requesterDept")} minimumHeads={1}
            onChange={ids => updateTarget(idx, { ...selected, departmentId: ids[0] })}/>}
          {node.target.kind === "users" && <ApproverPicker ids={node.target.userIds}
            onChange={userIds => updateTarget(idx, { kind: "users", userIds })}/>}
          {node.target.kind === "group" && <div className="ap-field">
            <PeoplePicker kinds={["group"]} label={t("approvals.target.group")} placeholder={t("approvals.target.group")}
              onPick={entry => updateTarget(idx, { kind: "group", groupId: entry.id })}/>
            {node.target.groupId && <span>{groups.find(group => node.target.kind === "group" && group.id === node.target.groupId)?.name ?? node.target.groupId}</span>}
          </div>}
          {node.target.kind === "manager_chain" && (
            <div className="ap-row">
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.designer.stopRule")}</span>
                <SelectControl
                  value={node.target.stopRule.kind}
                  onChange={(e) => {
                    const kind = e.target.value;
                    if (kind === "levels") updateTarget(idx, { kind: "manager_chain", stopRule: { kind: "levels", maxLevels: 2 } });
                    else if (kind === "until_title_or_role")
                      updateTarget(idx, { kind: "manager_chain", stopRule: { kind: "until_title_or_role", title: "" } });
                    else if (kind === "until_department_level")
                      updateTarget(idx, { kind: "manager_chain", stopRule: { kind: "until_department_level", targetDepth: 1 } });
                    else
                      updateTarget(idx, {
                        kind: "manager_chain",
                        stopRule: { kind: "until_approval_limit", source: "manager_chain", currency: draft.formSchema.defaultCurrency || "USD" },
                      });
                  }}
                >
                  <option value="levels">{t("approvals.stopRule.levels")}</option>
                  <option value="until_title_or_role">{t("approvals.stopRule.until_title_or_role")}</option>
                  {(departments.length > 0 || node.target.stopRule.kind === "until_department_level") && <option value="until_department_level">{t("approvals.stopRule.until_department_level")}</option>}
                  {(amountField || node.target.stopRule.kind === "until_approval_limit") && (
                    <option value="until_approval_limit">{t("approvals.stopRule.until_approval_limit")}</option>
                  )}
                </SelectControl>
              </label>
              <p className="ap-help">{t(`approvals.author.${node.target.stopRule.kind}`)}</p>
              {selected.kind === "manager_chain" && selected.stopRule.kind === "until_title_or_role" && (() => {
                const stop = selected.stopRule;
                return <>
                  <label className="ap-field"><span>{t("approvals.author.title")}</span>
                    <input value={stop.title ?? ""} onChange={e => updateTarget(idx, { ...selected, stopRule: { ...stop, title: e.target.value } })}/>
                  </label>
                  <label className="ap-field"><span>{t("approvals.designer.orgRole")}</span>
                    <SelectControl value={stop.roleId ?? ""} onChange={e => updateTarget(idx, { ...selected, stopRule: { ...stop, roleId: e.target.value || undefined } })}>
                      <option value="">{t("approvals.author.noRole")}</option>
                      {roles.map(role => <option key={role.id} value={role.id}>{role.name}</option>)}
                    </SelectControl>
                  </label>
                  <label className="ap-check"><Checkbox checked={!!stop.untilDepartmentHead}
                    onChange={e => updateTarget(idx, { ...selected, stopRule: { ...stop, untilDepartmentHead: e.target.checked } })}/>
                    {t("approvals.author.headStop")}</label>
                </>;
              })()}
              {selected.kind === "manager_chain" && selected.stopRule.kind === "until_department_level" && <label className="ap-field">
                <span>{t("approvals.author.depth")}</span>
                <input type="number" min={0} value={selected.stopRule.targetDepth}
                  onChange={e => updateTarget(idx, { ...selected, stopRule: { kind: "until_department_level", targetDepth: Math.max(0, Number(e.target.value)) } })}/>
              </label>}
              {selected.kind === "manager_chain" && selected.stopRule.kind === "until_approval_limit" &&
                <p>{t("approvals.author.basis", { field: routeFields.find(field => field.id === amountField)?.label ?? t("approvals.routing.fieldMissing"),
                  currency: selected.stopRule.currency ?? draft.formSchema.defaultCurrency ?? "USD" })}</p>}
              {node.target.stopRule.kind === "levels" && (
                <label className="ap-field" style={{ width: 120 }}>
                  <span>{t("approvals.designer.maxLevels")}</span>
                  <input
                    type="number"
                    min={1}
                    max={10}
                    value={node.target.stopRule.maxLevels}
                    onChange={(e) =>
                      updateTarget(idx, {
                        kind: "manager_chain",
                        stopRule: { kind: "levels", maxLevels: Math.max(1, Number(e.target.value) || 1) },
                      })
                    }
                  />
                </label>
              )}
            </div>
          )}

          {node.target.kind === "role" && (
            <label className="ap-field">
              <span>{t("approvals.designer.orgRole")}</span>
              <SelectControl
                value={node.target.roleId}
                onChange={(e) => updateTarget(idx, { kind: "role", roleId: e.target.value })}
              >
                {!node.target.roleId && <option value="">{t("approvals.author.noRole")}</option>}
                {roles.length === 0 && node.target.roleId && <option value={node.target.roleId}>{node.target.roleId}</option>}
                {roles.map((r) => (
                  <option key={r.id} value={r.id}>
                    {r.name}
                    {amountField && r.attributes?.approvalLimit
                      ? ` (${displayMoney(r.attributes.approvalLimit.amount, r.attributes.approvalLimit.currency)})`
                      : ""}
                  </option>
                ))}
              </SelectControl>
            </label>
          )}
        </div>
      </div>;
    })}</div>;
  }

  function updateSpecialCases(patch: Partial<ApprovalSpecialCasesConfig>) {
    setDraft((prev) => ({ ...prev, specialCases: { ...prev.specialCases, ...patch } }));
  }

  return (
    <div className="ap-form" style={{ gap: 18 }}>
      <div className="ap-panel-head" style={{ marginBottom: 0 }}>
        <div>
          <h1>{t("approvals.templates.heading")}</h1>
          {!editing && <p className="ap-muted">{t("approvals.templates.subtitle")}</p>}
        </div>
        {canManage && !editing && (
          <button type="button" className="ap-primary ap-btn-inline" onClick={openNew}>
            {t("approvals.templates.create")}
          </button>
        )}
      </div>

      {release && <DesignTools tool="review" stored slug={release.slug} directory={{ departments, groups, roles }}
        input={{ id: release.id, expectedRevision: release.updatedAt, design: release }}
        close={() => setRelease(undefined)} apply={() => {}} publish={review => void publishExisting(release.id, review)}/>}
      {!editing && error && (
        <p role="alert" className="ap-error">
          {error}
        </p>
      )}
      {!editing && notice && <p className="ap-notice" role="status">{notice}</p>}

      {editing ? (
        <DesignerWorkspace simple={!advanced} hasVersions={versions.length > 0}>
          {tool && <DesignTools directory={{ departments, groups, roles }} tool={tool} input={input} slug={draft.slug} close={() => setTool(undefined)}
            publish={() => { setTool(undefined); void saveTemplate(true); }}
            apply={design => {
              setBeforePlan(draft);
              setDraft({ ...draft, name: design.name, nodes: design.chainSpec.nodes, chain: design.chainSpec,
                formSchema: design.formSchema, specialCases: normalizeSpecialCases(design.specialCases) });
              setSelectNew(n => n + 1);
              setTool(undefined);
              setAdvanced(true);
            }}/>}
          <div className="ap-mode-bar">
            <div className="ap-command"><Button icon={Sparkles} variant="tonal" onClick={() => setTool("assistant")}>
              {t("approvals.author.assistant")}
            </Button></div>
            {beforePlan && <button type="button" onClick={() => { setDraft(beforePlan); setBeforePlan(undefined); setSelectNew(0); }}>
              {t("approvals.author.undoPlan")}
            </button>}
            <strong>{t(advanced ? "approvals.setup.advanced" : "approvals.setup.simple")}</strong>
            <button type="button" className="ap-secondary" onClick={() => setAdvanced(!advanced)}>
              {t(advanced ? "approvals.setup.simple" : "approvals.setup.advanced")}
            </button>
          </div>
          <div className="ap-designer-section" data-section="basics" tabIndex={-1}>
            <h3>{t("approvals.designer.basics")}</h3>
            <div className="ap-row">
              <label className="ap-field" style={{ flex: 2 }}>
                <span>{t("approvals.designer.name")}</span>
                <input type="text" value={savedStarterText(draft.slug, "name", draft.name, locale)} onChange={(e) => setDraft({ ...draft, name: e.target.value })} />
              </label>
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.classification")}</span>
                <SelectControl value={draft.category} onChange={e => setDraft({ ...draft, category: e.target.value })}>
                  {categories.filter(c => c.enabled).map(c => <option key={c.id} value={c.id}>{c.name}</option>)}
                </SelectControl>
              </label>
              {(departments.length > 0 || draft.scopeDepartmentId) && <div className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.designer.scopeDepartment")}</span>
                <DepartmentPicker disabled={!!draft.id} items={departments} ids={draft.scopeDepartmentId ? [draft.scopeDepartmentId] : []}
                  label={t("approvals.designer.scopeDepartment")} empty={t("approvals.designer.orgWide")}
                  onChange={ids => setDraft({ ...draft, scopeDepartmentId: ids[0] ?? "" })}/>
              </div>}
            </div>
            <label className="ap-field">
              <span>{t("approvals.routing.who")}</span>
              <SelectControl value={audience.kind} onChange={event => setAudience({ kind: event.target.value as ApprovalSubmitterAudience["kind"] })}>
                {["everyone", "departments", "groups", "roles", "users"].map(key =>
                  <option key={key} value={key}>{t(`approvals.routing.${key}`)}</option>)}
              </SelectControl>
            </label>
            {audience.kind === "users" ? <ApproverPicker submitters ids={audience.ids ?? []} onChange={ids => setAudience({ ...audience, ids })}/> :
              audience.kind !== "everyone" && <div className="ap-row">
                {audience.kind === "departments" ? <DepartmentPicker items={departments} multiple label={t("approvals.routing.departments")}
                  ids={audience.ids ?? []} onChange={ids => setAudience({ ...audience, ids })}/> : members.map(item => <label key={item.id} className="ap-check">
                  <input type="checkbox" checked={!!audience.ids?.includes(item.id)}
                    onChange={event => setAudience({ ...audience, ids: event.target.checked
                      ? [...(audience.ids ?? []), item.id] : audience.ids?.filter(id => id !== item.id) })}/>{item.name}
                </label>)}
                {audience.kind === "departments" && <label className="ap-check">
                  <input type="checkbox" checked={audience.includeDescendants !== false}
                    onChange={event => setAudience({ ...audience, includeDescendants: event.target.checked })}/>{t("approvals.routing.sub")}
                </label>}
              </div>}
            {audience.kind !== "everyone" && !audience.ids?.length && <p role="alert" className="ap-error">{t("approvals.routing.missing")}</p>}
            {advanced ? <label className="ap-field">
              <span>{t("approvals.designer.description")}</span>
              <textarea value={savedStarterText(draft.slug, "description", draft.description, locale)} onChange={(e) => setDraft({ ...draft, description: e.target.value })} />
            </label> : draft.description && <p className="ap-muted">{draft.description}</p>}
          </div>

          {!advanced ? <section className="ap-designer-section">
            <h3>{t("approvals.routing.fields")}</h3>
            {draft.formSchema.fields.map((field, idx) => <div className="ap-row" key={field.id}>
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t(`approvals.fieldType.${field.type}`)}</span>
                <input value={starterText(draft.slug, "field." + field.id, field.label, locale)}
                  onChange={event => updateField(idx, { label: event.target.value })}/>
              </label>
              <label className="ap-check"><input type="checkbox" checked={!!field.required}
                disabled={field.readOnly} onChange={event => updateField(idx, { required: event.target.checked })}/>
                {t("approvals.designer.required")}</label>
            </div>)}
          </section> : <>
          <div className="ap-designer-section" data-section="fields" tabIndex={-1}>
            <div className="ap-row" style={{ justifyContent: "space-between" }}>
              <h3 style={{ margin: 0 }}>{t("approvals.designer.formFields")}</h3>
              <div className="ap-row">
                <button type="button" className="ap-secondary ap-btn-inline" onClick={addSection}>
                  <Layers size={16} />
                  {t("approvals.designer.addSection")}
                </button>
                <button type="button" className="ap-secondary ap-btn-inline" onClick={addField}>
                  <Plus size={16} />
                  {t("approvals.designer.addField")}
                </button>
              </div>
            </div>
            {(draft.formSchema.sections?.length ?? 0) > 1 && (
              <div className="ap-form" style={{ gap: 8 }}>
                {draft.formSchema.sections!.map((sec, sIdx) => (
                  <div key={sec.id} className="ap-row" style={{ padding: 8, background: "var(--ow-color-surface-tonal)", borderRadius: 8 }}>
                    <span className="ap-pill">
                      <Layers size={14} /> {sIdx + 1}
                    </span>
                    <input
                      type="text"
                      style={{ flex: 1.5 }}
                      value={sec.title}
                      onChange={(e) => updateSection(sec.id, { title: e.target.value })}
                    />
                    <label className="ap-row" style={{ gap: 6 }}>
                      <GitBranch size={14} />
                      <SelectControl
                        value={encodeBranch(sec.nextAction)}
                        onChange={(e) => updateSection(sec.id, { nextAction: decodeBranch(e.target.value) })}
                      >
                        <option value="continue">{t("approvals.designer.branchContinue")}</option>
                        <option value="submit">{t("approvals.designer.branchSubmit")}</option>
                        {draft.formSchema.sections!.filter((o) => o.id !== sec.id).map((o) => (
                          <option key={o.id} value={`goto:${o.id}`}>
                            {t("approvals.designer.branchGoTo", { section: o.title || o.id })}
                          </option>
                        ))}
                      </SelectControl>
                    </label>
                    <button type="button" aria-label={t("approvals.action.remove")} onClick={() => removeSection(sec.id)}>
                      <Trash2 size={14} />
                    </button>
                  </div>
                ))}
              </div>
            )}
            {amountFields.length > 0 && (
              <details className="ap-field-settings" open={Boolean(amountField)}>
                <summary>{t("approvals.designer.fieldSettings")}</summary>
                <div className="ap-row">
                  <label className="ap-field" style={{ flex: 1 }}>
                    <span>{t("approvals.designer.amountField")}</span>
                    <SelectControl
                      value={draft.formSchema.amountFieldId ?? ""}
                      onChange={(e) =>
                        setDraft({
                          ...draft,
                          formSchema: { ...draft.formSchema, amountFieldId: e.target.value || undefined },
                        })
                      }
                    >
                      <option value="">{t("approvals.designer.none")}</option>
                      {amountFields.map((f) => (
                        <option key={f.id} value={f.id}>
                          {starterText(draft.slug, `field.${f.id}`, f.label, locale)} ({f.id})
                        </option>
                      ))}
                    </SelectControl>
                  </label>
                  {amountField && <label className="ap-field" style={{ width: 140 }}>
                    <span>{t("approvals.delegation.currency")}</span>
                    <input
                      type="text"
                      value={draft.formSchema.defaultCurrency ?? "USD"}
                      onChange={(e) =>
                        setDraft({
                          ...draft,
                          formSchema: { ...draft.formSchema, defaultCurrency: e.target.value },
                        })
                      }
                    />
                  </label>}
                </div>
              </details>
            )}
            {draft.formSchema.fields.map((field, idx) => {
              const hasChoices =
                field.type === "multiple_choice" ||
                field.type === "checkboxes" ||
                field.type === "dropdown" ||
                field.type === "single_select" ||
                field.type === "multi_select";
              const canOptionBranch = field.type === "multiple_choice" || field.type === "dropdown" || field.type === "single_select";
              const normalizedOptions: FormChoiceOption[] = normalizeFieldOptions(field.options) ?? [];
              const hasGrid = field.type === "multiple_choice_grid" || field.type === "checkbox_grid";
              const isText = field.type === "short_answer" || field.type === "short_text" || field.type === "paragraph";
              const isNum = field.type === "number" || field.type === "currency";
              const typeSelectValues: readonly ApprovalFieldType[] = FIELD_TYPES.includes(field.type)
                ? FIELD_TYPES
                : [...FIELD_TYPES, field.type];
              return (
                <div key={idx} className="ap-form" style={{ gap: 8, padding: 10, background: "var(--ow-color-surface-tonal)", borderRadius: 8 }}>
                  <div className="ap-row">
                    <label className="ap-field" style={{ flex: 1 }}>
                      <span>{t("approvals.designer.fieldId")}</span>
                      <input type="text" value={field.id} onChange={(e) => updateField(idx, { id: e.target.value })} />
                    </label>
                    <label className="ap-field" style={{ flex: 1.5 }}>
                      <span>{t("approvals.designer.fieldLabel")}</span>
                      <input type="text" value={starterText(draft.slug, `field.${field.id}`, field.label, locale)} onChange={(e) => updateField(idx, { label: e.target.value })} />
                    </label>
                    <label className="ap-field" style={{ flex: 1.1 }}>
                      <span>{t("approvals.designer.fieldType")}</span>
                      <SelectControl value={field.type} onChange={(e) => changeFieldType(idx, field, e.target.value as ApprovalFieldType)}>
                        {typeSelectValues.map((ft) => (
                          <option key={ft} value={ft}>
                            {t(`approvals.fieldType.${ft}`)}
                          </option>
                        ))}
                      </SelectControl>
                    </label>
                    {(draft.formSchema.sections?.length ?? 0) > 1 && (
                      <label className="ap-field" style={{ flex: 1 }}>
                        <span>{t("approvals.designer.fieldSection")}</span>
                        <SelectControl
                          value={field.sectionId ?? draft.formSchema.sections![0].id}
                          onChange={(e) => updateField(idx, { sectionId: e.target.value })}
                        >
                          {draft.formSchema.sections!.map((s) => (
                            <option key={s.id} value={s.id}>
                              {s.title || s.id}
                            </option>
                          ))}
                        </SelectControl>
                      </label>
                    )}
                    <label className="ap-check">
                      <input
                        type="checkbox"
                        checked={Boolean(field.required)}
                        onChange={(e) => updateField(idx, { required: e.target.checked })}
                      />
                      <span>{t("approvals.designer.required")}</span>
                    </label>
                    <button type="button" aria-label={t("approvals.action.remove")} onClick={() => removeField(idx)}>
                      <Trash2 size={16} />
                    </button>
                  </div>

                  {hasChoices && (
                    <div className="ap-form" style={{ gap: 6 }}>
                      {normalizedOptions.map((opt, oIdx) => (
                        <div key={opt.id} className="ap-row">
                          <input
                            type="text"
                            style={{ flex: 1.5 }}
                            value={starterChoice(draft.slug, field, opt.label, locale)}
                            onChange={(e) => {
                              const next = normalizedOptions.map((o, i) => (i === oIdx ? { ...o, label: e.target.value } : o));
                              updateField(idx, { options: next });
                            }}
                          />
                          {canOptionBranch && (draft.formSchema.sections?.length ?? 0) > 1 && (
                            <SelectControl
                              style={{ flex: 1 }}
                              value={encodeBranch(opt.branch)}
                              onChange={(e) => {
                                const next = normalizedOptions.map((o, i) =>
                                  i === oIdx ? { ...o, branch: decodeBranch(e.target.value) } : o,
                                );
                                updateField(idx, { options: next });
                              }}
                            >
                              <option value="continue">{t("approvals.designer.branchContinue")}</option>
                              <option value="submit">{t("approvals.designer.branchSubmit")}</option>
                              {draft.formSchema.sections!.filter((s) => s.id !== field.sectionId).map((s) => (
                                <option key={s.id} value={`goto:${s.id}`}>
                                  {t("approvals.designer.branchGoTo", { section: s.title || s.id })}
                                </option>
                              ))}
                            </SelectControl>
                          )}
                          {normalizedOptions.length > 1 && (
                            <button
                              type="button"
                              aria-label={t("approvals.action.remove")}
                              onClick={() => updateField(idx, { options: normalizedOptions.filter((_, i) => i !== oIdx) })}
                            >
                              <Trash2 size={14} />
                            </button>
                          )}
                        </div>
                      ))}
                      <div className="ap-row" style={{ gap: 12 }}>
                        <button
                          type="button"
                          className="ap-secondary ap-btn-inline"
                          onClick={() =>
                            updateField(idx, {
                              options: [...normalizedOptions, { id: `opt_${normalizedOptions.length + 1}`, label: t("approvals.draft.option", { index: normalizedOptions.length + 1 }) }],
                            })
                          }
                        >
                          <Plus size={16} />
                          {t("approvals.designer.addOption")}
                        </button>
                        <label className="ap-check">
                          <input
                            type="checkbox"
                            checked={Boolean(field.allowOther)}
                            onChange={(e) => updateField(idx, { allowOther: e.target.checked })}
                          />
                          <span>{t("approvals.designer.allowOther")}</span>
                        </label>
                      </div>
                    </div>
                  )}

                  {field.type === "linear_scale" && (
                    <div className="ap-row">
                      <label className="ap-field" style={{ width: 90 }}>
                        <span>{t("approvals.designer.scaleMin")}</span>
                        <input
                          type="number"
                          value={field.scaleMin ?? 1}
                          onChange={(e) => updateField(idx, { scaleMin: Number(e.target.value) })}
                        />
                      </label>
                      <label className="ap-field" style={{ width: 90 }}>
                        <span>{t("approvals.designer.scaleMax")}</span>
                        <input
                          type="number"
                          value={field.scaleMax ?? 5}
                          onChange={(e) => updateField(idx, { scaleMax: Number(e.target.value) })}
                        />
                      </label>
                    </div>
                  )}

                  {field.type === "rating" && (
                    <label className="ap-field" style={{ width: 120 }}>
                      <span>{t("approvals.designer.ratingMax")}</span>
                      <input
                        type="number"
                        min={1}
                        max={10}
                        value={field.ratingMax ?? 5}
                        onChange={(e) => updateField(idx, { ratingMax: Math.max(1, Number(e.target.value) || 5) })}
                      />
                    </label>
                  )}

                  {hasGrid && (
                    <div className="ap-row">
                      <label className="ap-field" style={{ flex: 1 }}>
                        <span>{t("approvals.designer.gridRows")}</span>
                        <input
                          type="text"
                          value={(field.gridRows ?? []).map((r) => r.label).join(", ")}
                          onChange={(e) =>
                            updateField(idx, {
                              gridRows: e.target.value
                                .split(",")
                                .map((s, i) => ({ id: `row_${i + 1}`, label: s.trim() }))
                                .filter((r) => r.label),
                            })
                          }
                        />
                      </label>
                      <label className="ap-field" style={{ flex: 1 }}>
                        <span>{t("approvals.designer.gridColumns")}</span>
                        <input
                          type="text"
                          value={(field.gridColumns ?? []).map((c) => c.label).join(", ")}
                          onChange={(e) =>
                            updateField(idx, {
                              gridColumns: e.target.value
                                .split(",")
                                .map((s, i) => ({ id: `col_${i + 1}`, label: s.trim() }))
                                .filter((c) => c.label),
                            })
                          }
                        />
                      </label>
                    </div>
                  )}

                  {(isText || isNum) && (
                    <div className="ap-row">
                      {isNum && (
                        <>
                          <label className="ap-field" style={{ width: 110 }}>
                            <span>{t("approvals.designer.validationMin")}</span>
                            <input
                              type="number"
                              value={field.validation?.min ?? field.min ?? ""}
                              onChange={(e) =>
                                updateField(idx, {
                                  min: e.target.value === "" ? undefined : Number(e.target.value),
                                  validation: { ...field.validation, min: e.target.value === "" ? undefined : Number(e.target.value) },
                                })
                              }
                            />
                          </label>
                          <label className="ap-field" style={{ width: 110 }}>
                            <span>{t("approvals.designer.validationMax")}</span>
                            <input
                              type="number"
                              value={field.validation?.max ?? field.max ?? ""}
                              onChange={(e) =>
                                updateField(idx, {
                                  max: e.target.value === "" ? undefined : Number(e.target.value),
                                  validation: { ...field.validation, max: e.target.value === "" ? undefined : Number(e.target.value) },
                                })
                              }
                            />
                          </label>
                        </>
                      )}
                      {isText && (
                        <label className="ap-field" style={{ flex: 1 }}>
                          <span>{t("approvals.designer.validationPattern")}</span>
                          <input
                            type="text"
                            placeholder={t("approvals.designer.validationPatternPlaceholder")}
                            value={field.validation?.pattern ?? ""}
                            onChange={(e) =>
                              updateField(idx, {
                                validation: { ...field.validation, pattern: e.target.value || undefined },
                              })
                            }
                          />
                        </label>
                      )}
                    </div>
                  )}
                </div>
              );
            })}
          </div>

          </>}
          <div className="ap-designer-section" data-section="chain" tabIndex={-1}>
            <div className="ap-row" style={{ justifyContent: "space-between" }}>
              <h3 style={{ margin: 0 }}>{t(advanced ? "approvals.designer.chainHeading" : "approvals.designer.nav.chain")}</h3>
              {!advanced && <div className="ap-command">
                <Button icon={Play} variant="tonal" onClick={() => setTool("simulation")}>{t("approvals.author.simulation")}</Button>
              </div>}
            </div>
            <label className="ap-check"><input type="checkbox" checked={!!draft.chain.showUpcomingProgress}
              onChange={event => setDraft({ ...draft, chain: { ...draft.chain, showUpcomingProgress: event.target.checked } })}/>
              {t("approvals.setup.progress")}</label>

            {!advanced && <label className="ap-field">
              <span>{t("approvals.routing.method")}</span>
              <SelectControl value={preset} disabled={preset === "custom"} onChange={event => chooseRoute(event.target.value)}>
                {(preset === "custom" || routes.current.has("custom")) && <option value="custom">{t("approvals.routing.custom")}</option>}
                <option value="manager">{t("approvals.target.manager")}</option>
                <option value="sequence">{t("approvals.routing.sequence")}</option>
                <option value="department_head">{t("approvals.target.department_head")}</option>
                <option value="users">{t("approvals.target.users")}</option>
                <option value="department_heads">{t("approvals.target.department_heads")}</option>
              </SelectControl>
            </label>}
            {advanced ? <RouteCanvas simulate={() => setTool("simulation")} key={draftSource + selectNew} defaultLast={selectNew > 0}
              nodes={draft.nodes} fields={routeFields} departments={departments}
              label={node => node.label ? starterText(draft.slug, "node." + node.id, node.label, locale) : t("approvals.designer.branchTitle")}
              change={nodes => setDraft(prev => ({ ...prev, nodes }))} create={makeNode}
              edit={(node, change) => renderRoute([node], nodes => change(nodes[0]))}/>
              : preset === "custom"
              ? <div className="ap-help">
                <p>{t("approvals.setup.preserved", { count: draft.nodes.length })}</p>
                <ol>{draft.nodes.map(node => <li key={node.id}>{node.label || t("approvals.designer.branchTitle")}</li>)}</ol>
                <button type="button" onClick={() => setAdvanced(true)}>{t("approvals.author.openRoute")}</button>
              </div>
              : renderRoute(draft.nodes, nodes => setDraft({ ...draft, nodes }))}
            {advanced && <details className="ap-copy-to">
              <summary>{t("approvals.author.cc")}</summary>
              <p className="ap-muted">{t("approvals.author.ccHelp")}</p>
              <ApproverPicker ids={draft.chain.copyToUserIds ?? []} submitters
                onChange={copyToUserIds => setDraft({ ...draft, chain: { ...draft.chain, copyToUserIds } })}/>
            </details>}
            {advanced && <RouteTest nodes={localized(draft.nodes)} fields={routeFields}/>}
            {advanced && <details className="ap-copy-to">
              <summary>{t("approvals.author.section.departmentOverrides")}</summary>
              <p className="ap-muted">{t("approvals.author.overrideHelp")}</p>
              {draft.departmentOverrides.map((item, index) => {
                const department = departments.find(d => d.id === item.departmentId);
                const name = department?.displayPath || department?.name || t("workspace.departments.unavailable");
                return <details key={item.departmentId} className="ap-override">
                  <summary>{name}</summary>
                  <div className="ap-row">
                    <label className="ap-check"><Checkbox checked={item.includeDescendants}
                      onChange={event => changeOverride(index, { includeDescendants: event.target.checked })}/>
                      {t("approvals.routing.sub")}
                    </label>
                    <button type="button" onClick={() => setDraft(prev => ({
                      ...prev, departmentOverrides: prev.departmentOverrides.filter((_, i) => i !== index),
                    }))}>{t("approvals.author.removeOverride")}</button>
                  </div>
                  {item.chainSpec ? <RouteCanvas defaultLast={false} nodes={item.chainSpec.nodes} departments={departments} fields={routeFields}
                    label={node => node.label || t("approvals.designer.branchTitle")} create={makeNode}
                    change={nodes => changeOverride(index, { chainSpec: { ...item.chainSpec, nodes } })}
                    edit={(node, change) => renderRoute([node], nodes => change(nodes[0]))}/> :
                    <p>{t("approvals.author.inherited")}</p>}
                </details>;
              })}
              <DepartmentPicker label={t("approvals.author.addOverride")} empty={t("approvals.author.addOverride")}
                items={departments} ids={[]} onChange={ids => {
                  const departmentId = ids[0];
                  if (!departmentId) return;
                  if (draft.departmentOverrides.some(item => item.departmentId === departmentId)) {
                    setError(t("approvals.author.alreadyConfigured"));
                    return;
                  }
                  setError("");
                  setDraft(prev => ({ ...prev, departmentOverrides: [...prev.departmentOverrides, {
                    departmentId, includeDescendants: false,
                    chainSpec: structuredClone({ ...prev.chain, nodes: prev.nodes }),
                  }] }));
                }}/>
            </details>}
            {needsApprovers && <p className="ap-error">{t("approvals.routing.validation")}</p>}
          </div>

          {/* All 6 Special Cases (B.3a) */}
          {advanced && <>
          <div className="ap-designer-section" data-section="specialCases" tabIndex={-1}>
            <h3>{t("approvals.designer.specialCasesHeading")}</h3>
            <p className="ap-help">{t("approvals.author.exceptions")}</p>
            <div className="ap-row">
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.special.approverIsSubmitter")}</span>
                <SelectControl
                  value={draft.specialCases.approverIsSubmitter}
                  onChange={(e) =>
                    updateSpecialCases({ approverIsSubmitter: e.target.value as "skip" | "escalate_next_level" })
                  }
                >
                  <option value="escalate_next_level">{t("approvals.special.escalateNext")}</option>
                  <option value="skip">{t("approvals.special.skip")}</option>
                </SelectControl>
              </label>
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.special.duplicateApprover")}</span>
                <SelectControl
                  value={draft.specialCases.duplicateApprover}
                  onChange={(e) =>
                    updateSpecialCases({ duplicateApprover: e.target.value as "auto_pass" | "require_each" })
                  }
                >
                  <option value="auto_pass">{t("approvals.special.autoPass")}</option>
                  <option value="require_each">{t("approvals.special.requireEach")}</option>
                </SelectControl>
              </label>
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.special.noApproverFound")}</span>
                <SelectControl
                  value={draft.specialCases.noApproverFound}
                  onChange={(e) =>
                    updateSpecialCases({
                      noApproverFound: e.target.value as "escalate_department_tree" | "route_to_template_admins" | "stop_with_reason",
                    })
                  }
                >
                  <option value="escalate_department_tree">{t("approvals.special.escalateDeptTree")}</option>
                  <option value="route_to_template_admins">{t("approvals.special.routeTemplateAdmins")}</option>
                  <option value="stop_with_reason">{t("approvals.special.stopWithReason")}</option>
                </SelectControl>
              </label>
            </div>

            <div className="ap-row">
              <label className="ap-field" style={{ width: 160 }}>
                <span>{t("approvals.special.remindHours")}</span>
                <input
                  type="number"
                  min={1}
                  value={draft.specialCases.timeouts.remindAfterHours}
                  onChange={(e) =>
                    updateSpecialCases({
                      timeouts: { ...draft.specialCases.timeouts, remindAfterHours: Math.max(1, Number(e.target.value) || 24) },
                    })
                  }
                />
              </label>
              <label className="ap-field" style={{ width: 160 }}>
                <span>{t("approvals.special.escalateHours")}</span>
                <input
                  type="number"
                  min={1}
                  value={draft.specialCases.timeouts.escalateAfterHours}
                  onChange={(e) =>
                    updateSpecialCases({
                      timeouts: { ...draft.specialCases.timeouts, escalateAfterHours: Math.max(1, Number(e.target.value) || 72) },
                    })
                  }
                />
              </label>
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.author.timeoutAction")}</span>
                <SelectControl value={draft.specialCases.timeouts.action} onChange={event => updateSpecialCases({
                  timeouts: { ...draft.specialCases.timeouts, action: event.target.value as ApprovalSpecialCasesConfig["timeouts"]["action"] },
                })}>
                  <option value="escalate_next_level">{t("approvals.author.toManager")}</option>
                  <option value="reassign_template_admins">{t("approvals.author.toAdmins")}</option>
                  <option value="expire">{t("approvals.author.expire")}</option>
                </SelectControl>
              </label>
            </div>
            {draft.specialCases.timeouts.escalateAfterHours <= draft.specialCases.timeouts.remindAfterHours &&
              <p role="alert" className="ap-error">{t("approvals.author.timing")}</p>}
            <div className="ap-row">
              <label className="ap-check">
                <Checkbox
                  checked={draft.specialCases.awayDelegate.enabled}
                  onChange={(e) =>
                    updateSpecialCases({ awayDelegate: { ...draft.specialCases.awayDelegate, enabled: e.target.checked } })
                  }
                />
                <span>{t("approvals.special.awayDelegate")}</span>
              </label>
              <label className="ap-check">
                <Checkbox
                  checked={draft.specialCases.separationOfDuties.enforceRoleConflicts}
                  onChange={(e) =>
                    updateSpecialCases({
                      separationOfDuties: { ...draft.specialCases.separationOfDuties, enforceRoleConflicts: e.target.checked },
                    })
                  }
                />
                <span>{t("approvals.special.enforceSod")}</span>
              </label>
            </div>
          </div>

          {/* Read-only Smart Table Reporting Sync (B.4) */}
          <div className="ap-designer-section" data-section="reporting" tabIndex={-1}>
            <h3>{t("approvals.designer.reportingHeading")}</h3>
            <p className="ap-muted">{t("approvals.designer.reportingHelp")}</p>
            <div className="ap-row">
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.designer.reportingFileId")}</span>
                <input
                  type="text"
                  value={draft.reportingBaseFileId}
                  onChange={(e) => setDraft({ ...draft, reportingBaseFileId: e.target.value })}
                />
              </label>
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.designer.reportingTableId")}</span>
                <input
                  type="text"
                  value={draft.reportingBaseTableId}
                  onChange={(e) => setDraft({ ...draft, reportingBaseTableId: e.target.value })}
                />
              </label>
              {draft.id && (
                <button
                  type="button"
                  className="ap-secondary ap-btn-inline"
                  disabled={busy || !draft.reportingBaseFileId.trim()}
                  onClick={syncReporting}
                >
                  <RefreshCw size={16} />
                  {t("approvals.designer.syncNow")}
                </button>
              )}
            </div>
          </div>

          {versions.length > 0 && (
            <div className="ap-designer-section" data-section="versions" tabIndex={-1}>
              <h3>{t("approvals.designer.versionsHeading")}</h3>
              <VersionCompare versions={versions} draft={{ ...draft, chainSpec: { ...draft.chain, nodes: draft.nodes } }}/>
            </div>
          )}

          </>}
          <div className="ap-row ap-designer-actions ap-command">
            {error && <p role="alert" className="ap-error">{error}</p>}
            {notice && <p role="status" className="ap-notice">{notice}</p>}
            {changed && <small className={draftError ? "ap-error" : "ap-muted"}>{t(draftError ? "approvals.chooser.failed" : restored ? "approvals.chooser.restored" : "approvals.chooser.saved")}</small>}
            <Button disabled={busy} onClick={() => {
              if (draftError && !window.confirm(t("approvals.chooser.lost"))) return;
              if (!changed) writeDraft(resumeKey);
              setEditing(false);
            }}>
              {t("approvals.action.cancel")}
            </Button>
            <Button variant="outlined" disabled={busy || !draft.name.trim() || needsApprovers} onClick={() => saveTemplate(false)}>
              {t("approvals.action.saveDraft")}
            </Button>
            <Button variant="filled" icon={Check} disabled={busy || !draft.name.trim() || needsApprovers} onClick={() => setTool("review")}>
              {t("approvals.action.savePublish")}
            </Button>
          </div>
        </DesignerWorkspace>
      ) : (
        <>
          {/* Published & Draft Templates List */}
          {(templates.length > 0 || !canManage) && <section className="ap-form">
            <h2>{t("approvals.templates.yourTemplates")}</h2>
            {templates.length === 0 ? (
              <p className="ap-muted">{t("approvals.templates.empty")}</p>
            ) : (
              <div className="ap-list">
                {templates.map((tpl) => (
                  <div key={tpl.id} className="ap-card">
                    <div className="ap-card-top">
                      <div className="ap-row">
                        <strong>{savedStarterText(tpl.slug, "name", tpl.name, locale)}</strong>
                        <span className={`ap-pill ap-pill-status-${tpl.status}`}>{t(`approvals.status.${tpl.status}`)}</span>
                        <span className="ap-muted">{categories.find(c => c.id === tpl.category)?.name}</span>
                        {tpl.activeVersion > 0 && (
                          <span className="ap-pill">{t("approvals.versionBadge", { version: tpl.activeVersion })}</span>
                        )}
                      </div>
                      <div className="ap-card-actions">
                        {tpl.status === "published" && (
                          <button type="button" className="ap-primary" onClick={() => onStartRequest(tpl.id)}>
                            {t("approvals.action.startRequest")}
                          </button>
                        )}
                        {tpl.canEdit && (
                          <>
                            <button type="button" className="ap-secondary" disabled={busy} onClick={() => openEdit(tpl)}>
                              {t("approvals.action.edit")}
                            </button>
                            <button type="button" disabled={busy} onClick={() => openEdit(tpl, true)}>
                              {t("approvals.routing.copy")}
                            </button>
                            {tpl.status === "draft" && (
                              <button type="button" className="ap-secondary" disabled={busy} onClick={() => setRelease(tpl)}>
                                {t("approvals.action.publish")}
                              </button>
                            )}
                            {tpl.status !== "archived" && (
                              <button type="button" className="ap-secondary ap-btn-inline" disabled={busy} onClick={() => archiveExisting(tpl.id)}>
                                <Archive size={16} />
                                {t("approvals.action.archive")}
                              </button>
                            )}
                          </>
                        )}
                      </div>
                    </div>
                    {tpl.description && <p className="ap-muted">{savedStarterText(tpl.slug, "description", tpl.description, locale)}</p>}
                  </div>
                ))}
              </div>
            )}
          </section>}

          {[true, false].map(simple => <section key={String(simple)} className="ap-form">
            <h2>{t(simple ? "approvals.setup.quick" : "approvals.templates.startersHeading")}</h2>
            <div className="ap-starters" data-simple={simple || undefined}>
              {starters.filter(item => !!item.simple === simple).map((starter) => (
                <article key={starter.slug} className={simple ? "ap-quick" : "ap-starter"}>
                  <div>
                    <div className="ap-row" style={{ justifyContent: "space-between", marginBottom: 6 }}>
                      <strong>{starter.name}</strong>
                      <span className="ap-pill">{categories.find(c => c.id === activeCategory(starter.category))?.name ?? t(`approvals.category.${starter.category}`)}</span>
                    </div>
                    <p className="ap-muted">{starter.description}</p>
                  </div>
                  {canManage && (
                    <div className="ap-row">
                      <button
                        type="button"
                        className="ap-primary"
                        disabled={busy}
                        onClick={() => publishStarter(starter)}
                      >
                        {t("approvals.templates.usePublish")}
                      </button>
                      <button
                        type="button"
                        className="ap-secondary"
                        disabled={busy}
                        onClick={() => customizeStarter(starter)}
                      >
                        {t("approvals.templates.customize")}
                      </button>
                    </div>
                  )}
                </article>
              ))}
            </div>
          </section>)}
        </>
      )}
    </div>
  );
}
