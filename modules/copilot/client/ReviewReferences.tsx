import { useEffect, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { ExternalLink, Lock } from "@open-workspace/client-core/ui/icons";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Select } from "@open-workspace/client-core/ui/Select";
import { usePendingAction } from "@open-workspace/client-core/ui/usePendingAction";
import { reviewReferenceIds, type ReviewReferencesView } from "@open-workspace/copilot-contracts";

/** On a review card show eligible evidence. In personal settings show only saved links, including removal after access loss. */
export function ReviewReferences({ id }: { id?: string }) {
  const t = useT();
  const actions = usePendingAction();
  const [projectId, setProjectId] = useState("");
  const [view, setView] = useState<ReviewReferencesView>();
  const [failed, setFailed] = useState(false);
  const [status, setStatus] = useState("");
  const [revision, setRevision] = useState(0);

  useEffect(() => {
    let active = true;
    setFailed(false);
    void callCapability<ReviewReferencesView>(reviewReferenceIds.list, { id, projectId: projectId || undefined })
      .then(result => { if (active) setView(result); }, () => { if (active) setFailed(true); });
    return () => { active = false; };
  }, [id, projectId, revision]);

  function reload(project: string) {
    setProjectId(project);
    setView(undefined);
    setRevision(value => value + 1);
  }

  async function update(input: object, remove: boolean) {
    setStatus("");
    try {
      await callCapability(reviewReferenceIds.set, input);
      setStatus(t(remove ? "copilot.reference.removed" : "copilot.reference.saved"));
      reload(id ? projectId : "");
    } catch {
      setFailed(true);
    }
  }

  const removeButton = (savedId: string) => <Button variant="outlined"
    {...actions.click(savedId, () => update({ remove: savedId }, true))}>{t("copilot.reference.remove")}</Button>;
  if (failed) return <div className="cp-pending-actions">
    <span role="alert" className="cp-error">{t("copilot.reference.failed")}</span>
    <Button variant="outlined" onClick={() => reload("")}>{t("copilot.call.retry")}</Button>
  </div>;
  if (!view) return <LoadingBar label={t("copilot.reference.title")}/>;
  if (!view.projects.length && !view.unavailable.length && !status) return null;
  return <section className="cp-review-references" aria-label={t("copilot.reference.title")}>
    <div className="cp-review-heading">
      <strong>{t("copilot.reference.title")}</strong>
      <span className="ag-detail"><Lock size={14} aria-hidden/>{t("copilot.reference.private")}</span>
    </div>
    {view.enabled && view.projects.length > 0 && <span className="ag-detail">{t("copilot.reference.hint")}</span>}
    {view.projects.length > 1 ? <Select label={t("copilot.reference.project")} value={view.projectId ?? ""}
      disabled={!!actions.pending} onChange={event => { setStatus(""); reload(event.target.value); }}>
      <option value="">{t("copilot.reference.choose")}</option>
      {view.projects.map(project => <option key={project.id} value={project.id}>{project.title}</option>)}
    </Select> : view.projects.length === 1 && <a className="ag-link" target="_blank" rel="noopener noreferrer"
      href={"#/projects/p/" + encodeURIComponent(view.projects[0].id)}>
      <UserText>{view.projects[0].title}</UserText><ExternalLink size={14} aria-hidden/>
    </a>}
    {view.projectId && !view.choices.length && id && <a className="ag-link"
      href={"#/projects/p/" + encodeURIComponent(view.projectId)}>{t("copilot.reference.addSources")}</a>}
    {view.choices.map(item => {
      const key = item.documentBinding + "/" + item.sourceBinding;
      return <div key={key} className="cp-review-source">
        <div>
          <span className="ag-detail"><UserText>{item.document}</UserText>
            {item.version && t("copilot.reference.version", { version: item.version })}</span>
          <div className="cp-review-quote"><UserText>{item.title}</UserText></div>
          <a className="ag-link" href={item.href} target="_blank" rel="noopener noreferrer" aria-description={item.title}>
            {t(item.kind === "approval" ? "copilot.reference.approval" : "copilot.reference.excerpt")}
            <ExternalLink size={14} aria-hidden/>
          </a>
        </div>
        {item.savedId ? removeButton(item.savedId) : <Button variant="outlined"
          {...actions.click(key, () => update({ id, projectId: view.projectId, documentBinding: item.documentBinding, sourceBinding: item.sourceBinding }, false))}>
          {t("copilot.reference.save")}
        </Button>}
      </div>;
    })}
    {view.unavailable.map(savedId => <div key={savedId} className="cp-review-source">
      <span className="ag-detail">{t("copilot.reference.unavailable")}</span>{removeButton(savedId)}
    </div>)}
    {status && <span role="status" className="ag-detail">{status}</span>}
  </section>;
}
