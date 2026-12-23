import { useT } from "@open-workspace/client-core/i18n";
import { UserText } from "@open-workspace/client-core/text";
import { definitionFields, definitionSubmission, type DefinitionReview } from "@open-workspace/core/knowledge";
import { appliesOnApproval, type WorkspaceRequest } from "@open-workspace/core/request";

export function definitionRequest(request?: WorkspaceRequest) {
  return request?.capability === definitionSubmission && appliesOnApproval(request);
}

function Value({ value }: { value: string | string[] }) {
  const t = useT();
  if (typeof value === "string") return <UserText>{value}</UserText>;
  if (!value.length) return <span className="rq-caption">{t("identity.request.definition.empty")}</span>;
  return <div className="rq-terms">{value.map(term => <span key={term}><UserText>{term}</UserText></span>)}</div>;
}

export function DefinitionPreview({ request }: { request: WorkspaceRequest }) {
  const t = useT();
  const review = request.input as unknown as DefinitionReview | undefined;
  if (!review) return <p role="alert" className="rq-preview">{t("identity.request.definition.missing")}</p>;
  const changed = definitionFields.filter(field => JSON.stringify(review.before[field]) !== JSON.stringify(review.after[field]));
  return <section className="rq-preview rq-definition">
    {request.message && <div><h3>{t("identity.request.definition.reason")}</h3><p><UserText>{request.message}</UserText></p></div>}
    {changed.map(field => <div key={field}>
      <h3>{t(`identity.request.definition.${field}`)}</h3>
      <dl className="rq-difference">{(["before", "after"] as const).map(side =>
        <div key={side}><dt>{t(`identity.request.definition.${side}`)}</dt><dd><Value value={review[side][field]}/></dd></div>)}</dl>
    </div>)}
    {!request.mayDecide && <p className="rq-caption">{t(request.state === "approved" ? "identity.request.definition.done"
      : request.state === "waiting" ? "identity.request.definition.pending" : "identity.request.definition.ended")}</p>}
  </section>;
}
