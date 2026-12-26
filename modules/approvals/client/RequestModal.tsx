import { readDraft, rememberChoices, savedChoices, startOf, useApprovalScope, writeDraft } from "./drafts";
import { DefinitionChoice, DefinitionRequest, useDefinitions } from "./DefinitionRequest";
import { formKey, TemplateChooser } from "./TemplateChooser";
import { LeaveCover } from "./CoverFields";
import type { ApprovalCover } from "@open-workspace/core/approvals";
import type { ApprovalFormProps } from "@open-workspace/client-core/apps";
import { displayMoney } from "@open-workspace/client-core/localization";
import { useEffect, useId, useMemo, useRef, useState } from "react";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { PeoplePicker } from "@open-workspace/client-core/people/PeoplePicker";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { ConfirmAction, errorText, Modal } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { CircleAlert, ShieldCheck, X } from "@open-workspace/client-core/ui/icons";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import {
  answersInCurrency,
  approvalFormFieldsOf,
  currencyChoice,
  normalizeFieldOptions,
  type ApprovalAttachment,
  type ApprovalRequestDetail,
  type ApprovalRoutePreview,
  type ApprovalTemplateView,
} from "@open-workspace/core/approvals";
import { approvalsApi } from "./api";
import { savedStarterText, starterSchema } from "@open-workspace/core/approval-starters";
import ApprovalMaterials from "./ApprovalMaterials";
import { FormFieldsInput } from "./FormFieldsInput";
import "./approvals.css";

interface RequestModalProps {
  categories?: import("@open-workspace/core/approvals").ApprovalCategory[];
  templates: ApprovalTemplateView[];
  initialTemplateId?: string;
  onOpenTemplates?: () => void;
  onClose: () => void;
  onCreated: (detail: ApprovalRequestDetail) => void;
}

function initialValuesFor(template?: ApprovalTemplateView): Record<string, unknown> {
  if (!template) return {};
  const init: Record<string, unknown> = {};
  for (const field of approvalFormFieldsOf(template.formSchema)) {
    const opts = normalizeFieldOptions(field.options);
    if (field.type === "single_select" && opts?.length) init[field.id] = opts[0].label;
    else if (field.type === "line_items") {
      const cols = field.lineItemColumns ?? field.columns ?? [];
      const row: Record<string, unknown> = {};
      for (const col of cols) row[col.id] = col.type === "number" || col.type === "currency" ? 0 : "";
      init[field.id] = field.lineItemColumns && !field.columns ? { rows: [row], total: 0 } : [row];
    } else if (field.type === "checkbox") init[field.id] = false;
  }
  // The currency requests start in comes before the first one the form happens to list.
  const start = startOf(template);
  const own = currencyChoice(template.formSchema, start);
  if (own && Object.hasOwn(init, own.fieldId)) init[own.fieldId] = own.label;
  return answersInCurrency(template.formSchema, init, start);
}

function OnBehalfOf({ userId, name, template }: { userId?: string; name: string; template: string }) {
  const [before, after = ""] = template.split("\u0000");
  if (!userId) return <>{before}{name}{after}</>;
  return <>{before}<PersonChip id={userId} name={name} size={18} />{after}</>;
}

interface FormDraft {
  title: string;
  formValues: Record<string, unknown>;
  cover?: ApprovalCover;
  files: ApprovalAttachment[];
  relatedRequestIds: string[];
  copyTo: { id: string; name: string }[];
}

export function RequestModal(props: RequestModalProps | ApprovalFormProps) {
  const scope = useApprovalScope();
  const direct = "onSubmit" in props;
  const [selection, select] = useState(direct ? undefined : props.initialTemplateId);
  const [reset, setReset] = useState(0);
  const published = props.templates.filter(item => item.status === "published");
  const definitions = useDefinitions(!direct && !props.initialTemplateId, scope);
  const [editing, edit] = useState(false);
  const owned = definitions.data?.types.length ? definitions.data : undefined;
  if (owned && (editing || !published.length)) return <DefinitionRequest key={scope} data={owned} close={props.onClose}/>;
  const current = published.find(item => item.id === selection) ?? (direct || published.length === 1 ? published[0] : undefined);
  const draftKey = !direct && current ? formKey(scope, current) : "";
  return <RequestForm key={[scope, current?.id, current?.activeVersion, reset].join(":")} props={props} template={current}
    definitions={definitions} openDefinition={owned ? () => edit(true) : undefined}
    scope={scope} draftKey={draftKey} select={select} reset={() => setReset(reset + 1)}/>;
}

function RequestForm({ props, template, scope, draftKey, select, reset, definitions, openDefinition }: {
  definitions: ReturnType<typeof useDefinitions>; openDefinition?: () => void;
  props: RequestModalProps | ApprovalFormProps; template?: ApprovalTemplateView;
  scope: string; draftKey: string; select: (id: string) => void; reset: () => void;
}) {
  const { templates, onClose } = props;
  const categories = "categories" in props ? props.categories : undefined;
  const category = categories?.find(c => c.id === (template?.publishedCategory ?? template?.category));
  const host = "onSubmit" in props ? props : undefined;
  const { onOpenTemplates } = "onCreated" in props ? props : {};
  const initialTitle = host?.initialTitle ?? "";
  const t = useT();
  const titleId = useId();
  const fields = useRef<HTMLDivElement>(null);
  const routePreview = useRef<HTMLElement>(null);
  const onBehalfTemplate = t("approvals.onBehalfOf", { name: "\u0000" });
  const published = templates.filter((item) => item.status === "published");
  const [saved] = useState(() => readDraft<FormDraft>(draftKey));
  const [discard, setDiscard] = useState(false);
  const [failed, setFailed] = useState(false);
  const choosing = !template && published.length > 1;
  const templateId = template?.id ?? "";

  const locale = useLocale();
  const schema = useMemo(() => template && starterSchema(template.slug, template.formSchema, locale), [template, locale]);
  const [submitted, setSubmitted] = useState(false);
  const [title, setTitle] = useState(saved?.title ?? initialTitle);
  // Kept from when the form opened: a setting changed meanwhile is for the next request, not for the one being written.
  const [initial] = useState(() => !host ? initialValuesFor(template) : template ? answersInCurrency(template.formSchema, {}, startOf(template)) : {});
  const [formValues, setFormValues] = useState<Record<string, unknown>>(saved?.formValues ?? initial);
  const [cover, setCover] = useState<ApprovalCover | undefined>(saved?.cover);
  const [files, setFiles] = useState<ApprovalAttachment[]>(saved?.files ?? []);
  const [relatedRequestIds, setRelatedRequestIds] = useState<string[]>(saved?.relatedRequestIds ?? []);
  const [copyTo, setCopyTo] = useState<{ id: string; name: string }[]>(saved?.copyTo ?? []);
  const [preview, setPreview] = useState<ApprovalRoutePreview | null>(null);
  const [previewLoading, setPreviewLoading] = useState(false);
  const [previewError, setPreviewError] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const dirty = !host && !!templateId && !!(title || cover || files.length || relatedRequestIds.length || copyTo.length ||
    JSON.stringify(formValues) !== JSON.stringify(initial));
  useEffect(() => {
    if (host || !templateId) return;
    const draft = dirty ? { title, formValues, cover, files, relatedRequestIds, copyTo } : undefined;
    const ok = writeDraft(draftKey, draft);
    setFailed(!ok && dirty);
  }, [draftKey, title, formValues, cover, files, relatedRequestIds, copyTo, dirty]);

  function close() {
    if (busy || failed && !window.confirm(t("approvals.chooser.lost"))) return;
    onClose();
  }
  function pick(id: string) {
    if (failed && !window.confirm(t("approvals.chooser.lost"))) return;
    select(id);
  }

  // Live pre-submit route preview whenever template or form values change (B.3)
  useEffect(() => {
    if (!templateId) {
      setPreview(null);
      return;
    }
    let live = true;
    setPreviewLoading(true);
    setPreviewError("");
    const timer = setTimeout(() => {
      approvalsApi
        .previewRoute({ templateId, formValues })
        .then((res) => {
          if (live) {
            setPreview(res);
            setPreviewLoading(false);
          }
        })
        .catch((cause) => {
          if (live) {
            setPreview(null);
            setPreviewError(errorText(cause));
            setPreviewLoading(false);
          }
        });
    }, 180);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [templateId, formValues, locale]);

  const fieldErrors = preview?.fieldErrors ?? [];
  const routingErrors = preview?.blockingErrors.filter(message => !fieldErrors.some(issue => issue.message === message)) ?? [];

  async function submit() {
    setSubmitted(true);
    if (busy || !templateId || previewLoading || preview?.templateId !== templateId) return;
    if (preview.blockingErrors.length) {
      // The footer stays in view even when the invalid field is several screens away.
      requestAnimationFrame(() => {
        const field = fields.current?.querySelector<HTMLElement>("[data-invalid]");
        const issue = field ?? fields.current?.querySelector<HTMLElement>('[role="alert"]');
        issue?.scrollIntoView({ block: "center" });
        field?.querySelector<HTMLElement>("input, textarea, select, [contenteditable]")?.focus({ preventScroll: true });
      });
      return;
    }
    setBusy(true);
    setError("");
    try {
      const input = {
        templateId,
        ...(title.trim() ? { title: title.trim() } : {}),
        formValues,
        copyToUserIds: copyTo.map((p) => p.id),
      };
      if ("onSubmit" in props) await props.onSubmit(input);
      else {
        const created = await approvalsApi.createRequest({
          ...input, leaveCover: cover, attachments: files.map(({ fileId }) => ({ fileId })), relatedRequestIds,
        });
        writeDraft(draftKey);
        const recent = scope && scope + ".recent";
        rememberChoices(recent, [templateId, ...savedChoices(recent).filter(id => id !== templateId)].slice(0, 5));
        props.onCreated(created);
      }
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Modal onClose={close} className={published.length ? "ap-modal" : "ap-modal ap-compact"} labelledBy={titleId}>
      <div className="ap-panel-head" data-testid={host?.testIds?.dialog}>
        <h2 id={titleId}>{t("approvals.new.title")}</h2>
        <IconButton icon={X} label={t("approvals.action.close")} disabled={busy} onClick={close} />
      </div>

      {!host && !busy && (openDefinition || definitions.failed) &&
        <DefinitionChoice open={openDefinition} failed={definitions.failed} retry={definitions.retry}/>}
      {!published.length && definitions.loading ? <LoadingBar label={t("approvals.loading")}/> : published.length === 0 ? (
        <p className="ap-modal-body ap-muted">{t(onOpenTemplates ? "approvals.new.noTemplates" : "approvals.new.askAdmin")}</p>
      ) : (
        <div className={choosing ? "ap-modal-body" : "ap-modal-body ap-modal-grid"}>
          {choosing ? <TemplateChooser categories={categories} templates={published} scope={scope} pick={pick}/> : <>
          <div className="ap-form" ref={fields}>
            <div className="ap-row">
              <label className="ap-field" style={{ flex: 1 }}>
                <span>{t("approvals.new.template")}</span>
                <SelectControl data-testid={host?.testIds?.template} value={templateId} onChange={e => pick(e.target.value)} disabled={busy || published.length === 1}>
                  {published.map(item => <option key={item.id} value={item.id}>{savedStarterText(item.slug, "name", item.name, locale)}</option>)}
                </SelectControl>
              </label>
              {!host && published.length > 1 && <button type="button" disabled={busy} onClick={() => pick("")}>{t("approvals.chooser.browse")}</button>}
            </div>
            {dirty && <div className="ap-step-head">
              <small className={failed ? "ap-error" : "ap-muted"}>{t(failed ? "approvals.chooser.failed" : saved ? "approvals.chooser.restored" : "approvals.chooser.saved")}</small>
              <button type="button" disabled={busy} onClick={() => setDiscard(true)}>{t("approvals.chooser.discard")}</button>
              {discard && <ConfirmAction title={t("approvals.chooser.discardConfirm")} action={t("approvals.chooser.discard")}
                onClose={() => setDiscard(false)} onConfirm={() => { writeDraft(draftKey); reset(); }}>
                <p>{title || template?.name}</p>
              </ConfirmAction>}
            </div>}

            {category && <span className="ap-muted">{t("approvals.categoryLabel", { name: category.name })}</span>}
            {template?.description && <p className="ap-muted">{savedStarterText(template.slug, "description", template.description, locale)}</p>}

            <label className="ap-field">
              <span>{t("approvals.new.customTitle")}</span>
              <input
                type="text"
                value={title}
                placeholder={t("approvals.new.customTitlePlaceholder")}
                disabled={busy}
                onChange={(e) => setTitle(e.target.value)}
              />
            </label>

            {template && schema && (
              <FormFieldsInput key={template.id} schema={schema} templateSlug={template.slug} values={formValues}
                onChange={setFormValues} disabled={busy} fieldErrors={fieldErrors} submitted={submitted} />
            )}

            {schema && host?.supplement?.({ schema, values: formValues, onChange: setFormValues, disabled: busy })}

            {!host && schema?.leaveDates && <LeaveCover value={cover} onChange={setCover} templates={published} busy={busy}/>}
            {!host && template && <ApprovalMaterials files={files} requestIds={relatedRequestIds} disabled={busy}
              onChange={(attachments, ids) => { setFiles(attachments); setRelatedRequestIds(ids); }}/>}

            <details className="ap-field ap-copy-to" open={!!copyTo.length}>
              <summary>{t("approvals.new.copyTo")}</summary>
              <PeoplePicker
                label={t("approvals.new.copyTo")}
                placeholder={t("approvals.new.copyToPlaceholder")}
                kinds={["person"]}
                disabled={busy}
                exclude={copyTo.map((p) => p.id)}
                onPick={(entry) => setCopyTo((prev) => (prev.some((p) => p.id === entry.id) ? prev : [...prev, { id: entry.id, name: entry.name }]))}
              />
              {copyTo.length > 0 && (
                <div className="ap-chip-row">
                  {copyTo.map((person) => (
                    <span key={person.id} className="ap-pill" style={{ paddingBlock: 2, paddingInline: "3px 6px" }}>
                      <PersonChip id={person.id} name={person.name} size={20} />
                      <button
                        type="button"
                        aria-label={t("approvals.action.remove")}
                        style={{ padding: 2 }}
                        onClick={() => setCopyTo((prev) => prev.filter((p) => p.id !== person.id))}
                      >
                        <X size={14} />
                      </button>
                    </span>
                  ))}
                </div>
              )}
            </details>
          </div>

          <aside ref={routePreview} tabIndex={-1} className="ap-section-box ap-section-tonal" aria-live="polite">
            <div className="ap-row" style={{ justifyContent: "space-between" }}>
              <h3 className="ap-btn-inline" style={{ margin: 0 }}>
                <ShieldCheck size={16} />
                {t("approvals.preview.title")}
              </h3>
              {preview && <span className="ap-pill">{t("approvals.versionBadge", { version: preview.templateVersion })}</span>}
            </div>

            {previewLoading && <LoadingBar label={t("approvals.preview.loading")}/>}
            {previewError && (
              <p role="alert" className="ap-error">
                {previewError}
              </p>
            )}

            {preview && (
              <>
                {preview.amount !== undefined && (
                  <p className="ap-muted">
                    {t("approvals.preview.total", {
                      amount: displayMoney(preview.amount, preview.currency ?? "USD"),
                    })}
                  </p>
                )}

                {fieldErrors.length > 0 && <p className="ap-muted">{t("approvals.preview.incomplete")}</p>}
                {routingErrors.length > 0 && (
                  <div role="alert" className="ap-error">
                    {routingErrors.map((msg, i) => (
                      <div key={i} className="ap-btn-inline">
                        <CircleAlert size={14} />
                        <span>{msg}</span>
                      </div>
                    ))}
                  </div>
                )}

                {preview.warnings.length > 0 && (
                  <div className="ap-muted">
                    {preview.warnings.map((msg, i) => (
                      <div key={i}>{msg}</div>
                    ))}
                  </div>
                )}

                <div className="ap-steps">
                  {preview.steps.map((step) => (
                    <div key={`${step.stepOrder}-${step.stepSpecId}`} className="ap-step">
                      <div className="ap-step-head">
                        <strong>
                          {step.stepOrder + 1}. {step.label}
                        </strong>
                        {step.approvers.length > 1 && <span className="ap-pill">
                          {step.mode === "all" ? t("approvals.mode.all") : t("approvals.mode.any_one")}
                        </span>}
                      </div>
                      {step.skippedReason ? (
                        <small className="ap-muted">{step.skippedReason}</small>
                      ) : (
                        <div className="ap-chip-row">
                          {step.approvers.map((person) => (
                            <span
                              key={person.userId}
                              className={`ap-pill${person.delegatedFromName ? " ap-pill-delegate" : ""}`}
                              style={{ paddingBlock: 2, paddingInline: "3px 10px" }}
                            >
                              <PersonChip id={person.userId} name={person.name} size={20} />
                              {person.roleName ? ` (${person.roleName})` : ""}
                              {person.approvalLimit
                                ? ` · ${displayMoney(person.approvalLimit.amount, person.approvalLimit.currency)}`
                                : ""}
                              {person.delegatedFromName ? (
                                <span className="ap-proxy"><OnBehalfOf userId={person.delegatedFromUserId} name={person.delegatedFromName} template={onBehalfTemplate} /></span>
                              ) : null}
                            </span>
                          ))}
                        </div>
                      )}
                      {step.autoPassCandidate && (
                        <small className="ap-muted">{t("approvals.preview.autoPassHint")}</small>
                      )}
                    </div>
                  ))}
                </div>

                {preview.copyTo.length > 0 && (
                  <div>
                    <small className="ap-muted">{t("approvals.preview.copyToList")}</small>
                    <div className="ap-chip-row" style={{ marginTop: 4 }}>
                      {preview.copyTo.map((c) => (
                        <span key={c.userId} className="ap-pill" style={{ paddingBlock: 2, paddingInline: "3px 10px" }}>
                          <PersonChip id={c.userId} name={c.name} size={20} />
                        </span>
                      ))}
                    </div>
                  </div>
                )}
              </>
            )}
          </aside>
          </>}
        </div>
      )}

      {error && (
        <p role="alert" className="ap-error">
          {error}
        </p>
      )}

      <footer className="ap-modal-footer">
        {!choosing && published.length > 0 && (
          <IconButton
            className="ap-jump-preview"
            icon={ShieldCheck}
            label={t("approvals.preview.title")}
            onClick={() => {
              routePreview.current?.focus({ preventScroll: true });
              routePreview.current?.scrollIntoView({ block: "start" });
            }}
          />
        )}
        <button type="button" onClick={close} disabled={busy}>
          {t(published.length || onOpenTemplates ? "approvals.action.cancel" : "approvals.action.close")}
        </button>
        {choosing ? null : published.length ? (
          <button
            type="button"
            className="ap-primary"
            disabled={busy || !!cover && (!cover.delegateUserId || cover.templateIds?.length === 0) || !templateId || previewLoading || !preview || routingErrors.length > 0}
            data-testid={host?.testIds?.submit}
            onClick={submit}
          >
            {t("approvals.action.submit")}
          </button>
        ) : !definitions.loading && onOpenTemplates && (
          <button type="button" className="ap-primary" onClick={onOpenTemplates}>
            {t("approvals.new.openTemplates")}
          </button>
        )}
      </footer>
    </Modal>
  );
}
