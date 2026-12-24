import { displayDateTime } from "@open-workspace/client-core/model";
import { lazy, useState } from "react";
import { useModelsConfigured } from "@open-workspace/client-core/account";
import type { AppPageProps } from "@open-workspace/client-core/apps";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Card } from "@open-workspace/client-core/ui/Card";
import { callCapability, capabilityLabel } from "@open-workspace/client-core/capabilities";
import { FlowReview } from "./FlowReview";
import { PendingChangesPanel, usePendingChanges } from "./PendingChangesPanel";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { usePendingAction, type PendingAction } from "@open-workspace/client-core/ui/usePendingAction";
import { UserText } from "@open-workspace/client-core/text";
import { Check, CircleAlert, CirclePause, ExternalLink, Play, ProgressActivity, StopCircle, Workflow, X } from "@open-workspace/client-core/ui/icons";
import { CALENDAR_EVENT_RESOURCE, type FailureView } from "@open-workspace/copilot-contracts";
import { pendingChangeCapabilities } from "@open-workspace/core/pending-changes";
import { requestOperations, requestPage, type WorkspaceRequest } from "@open-workspace/core/request";
import type { ResourceRef } from "@open-workspace/core/resource";
import { FILE_RESOURCE } from "@open-workspace/core/surface";
import { useAgent } from "./agent-store";
import { AgentFaceView, type FaceState } from "./face";
import { useAsked, useWorkStatus } from "./work-store";
import "./copilot.css";

/** Current work and decisions live in Ask. The account rail owns policies and activity. */

const faceOf: Record<string, FaceState> = { working: "working", stopped: "blocked", outOfBudget: "blocked", notConfigured: "blocked", suspended: "blocked", off: "idle", idle: "idle", outsideHours: "idle" };

/** Where something the agent made lives, to open it there. */
export function hrefOf(resource: ResourceRef | undefined): string | undefined {
  if (!resource) return undefined;
  if (resource.type === FILE_RESOURCE) return `/d/${encodeURIComponent(resource.id)}`;
  if (resource.type === CALENDAR_EVENT_RESOURCE) return "#/calendar";
  // A flow the agent decided about opens in Flows (WA4).
  if (resource.type === "automation.flow") return `#/flows/f/${encodeURIComponent(resource.id)}`;
  return undefined;
}

const AssistantSettings = lazy(() => import("./AssistantSettings"));
const PrivateConversation = lazy(() => import("./PrivateConversation"));

export default function AgentPage(props: AppPageProps) {
  return props.route.split("?")[0] === "/chat/agent" ? <PrivateConversation/> : <AssistantSettings {...props}/>;
}

type Work = ReturnType<typeof useWorkStatus>;

export function TaskOverview({ work, files }: { work: Work; files: AppPageProps["files"] }) {
  const t = useT();
  const locale = useLocale();
  const modelsConfigured = useModelsConfigured();
  const { agent } = useAgent();
  const { status, error, load } = work;
  const actions = usePendingAction();
  const [problem, setProblem] = useState("");
  const act = (key: string, work: () => Promise<unknown>) => actions.run(key, async () => {
    setProblem("");
    try { await work(); } catch (failure) { setProblem(failure instanceof Error ? failure.message : String(failure)); }
    await load();
  });
  const time = (at: number) => displayDateTime(at);
  const heldByMonthlyBudget = status?.state === "idle" && status.failures.some(failure => failure.budgetPeriod === "month");
  const running = Boolean(status?.current.length) && status?.state !== "stopped";
  const canCheck = status?.proactive.on && !running && !heldByMonthlyBudget && (status.state === "idle" || status.state === "outsideHours");
  const canResume = status?.state === "stopped" && (status.stopSource === "work" || (!status.stopSource && status.stoppedAt !== undefined));
  let reason = `copilot.work.reason.${status?.state}`;
  if (heldByMonthlyBudget) reason = "copilot.work.reason.monthlyBudget";
  if (status?.stopSource === "account") reason = "copilot.work.reason.accountPaused";
  if (status?.stopSource === "organization") reason = "copilot.work.reason.organizationStopped";

  return <>
    {status === undefined && <LoadingBar label={t("copilot.loading")}/>}
    {status === null && <p className={modelsConfigured ? "cp-error" : "ag-empty"} role={modelsConfigured ? "alert" : "status"}>{error || t("copilot.work.noAgent")}</p>}
    {status && <>
      <header className="ag-head">
        {agent && <AgentFaceView face={agent.face} seed={agent.id} size={56} state={faceOf[status.state] ?? "idle"} label={agent.label} still={status.state === "stopped" || status.state === "suspended"}/>}
        <div className="ag-who">
          <h1 className="ag-name">{status.agent.name}</h1>
          <p className="ag-state" data-state={status.state}>
            <span className="ag-chip">{t(status.stopSource === "account" ? "copilot.work.state.paused" : `copilot.work.state.${status.state}`)}</span>
            <span className="ag-reason">{t(reason, { name: status.agent.name })}</span>
          </p>
          {status.nextWake !== undefined && <p className="ag-next-check">{t("copilot.work.nextCheck", { time: new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short", timeZone: status.hours.timeZone }).format(status.nextWake), zone: status.hours.timeZone })}</p>}
        </div>
        <div className="ag-actions">
          {running && <Button variant="outlined" icon={StopCircle} title={t("copilot.work.stopEffect")} {...actions.button("stop")} onClick={() => act("stop", () => callCapability("copilot.agent.stop"))}>{t("copilot.work.stop")}</Button>}
          {canCheck && <Button variant="outlined" {...actions.button("wake")} onClick={() => act("wake", () => callCapability("copilot.agent.wake"))}>{t("copilot.work.checkNow")}</Button>}
          {canResume && <Button variant="outlined" icon={Play} {...actions.button("resume")} onClick={() => act("resume", () => callCapability("copilot.agent.resume"))}>{t("copilot.work.resume")}</Button>}
          {status.stopSource === "account" && <Button variant="outlined" href="#/agents">{t("copilot.work.myAgents")}</Button>}
        </div>
      </header>
      {problem && <p className="cp-error" role="alert">{problem}</p>}

      <Card className="ag-overview">
        {status.failures.length > 0 && <section className="ag-section" aria-labelledby="ag-failures">
          <h2 id="ag-failures">{t("copilot.work.failures")}<span className="ag-count">{status.failures.length}</span></h2>
          <ul className="ag-list">{status.failures.map((failure) => <Failure key={failure.id} failure={failure} name={status.agent.name}/>)}</ul>
        </section>}

        <section className="ag-section" aria-labelledby="ag-now">
          <h2 id="ag-now">{t("copilot.work.now")}{status.current.length > 0 && <span className="ag-count">{status.current.length}</span>}</h2>
          {status.current.length
            ? <ul className="ag-list">{status.current.map((work) => <li key={work.run} className="ag-row"><ProgressActivity size={18} className="cp-spin"/><span className="ag-text"><UserText>{work.prompt}</UserText></span><span className="ag-time">{time(work.startedAt)}</span></li>)}</ul>
            : <p className="ag-empty">{t("copilot.work.nothingNow")}</p>}
        </section>

        {status.outputs.length > 0 && <section className="ag-section" aria-labelledby="ag-outputs">
          <h2 id="ag-outputs">{t("copilot.work.outputs")}<span className="ag-count">{status.outputs.length}</span></h2>
          <ul className="ag-list">{status.outputs.map((entry) => {
              const file = entry.resource?.type === FILE_RESOURCE ? files.find(item => item.id === entry.resource?.id) : undefined;
              const action = capabilityLabel(t, entry.capability, { description: entry.title, input: file });
              const href = hrefOf(entry.resource);
              return <li key={entry.id} className="ag-row">
                <span className="ag-text">
                  <UserText>{file ? file.name : action}</UserText>
                  <span className="ag-detail">{file && action} {time(entry.at)}</span>
                </span>
                {href && <a className="ag-link" href={href}><ExternalLink size={16}/>{t("copilot.work.open")}</a>}
              </li>;
            })}</ul>
        </section>}
      </Card>
    </>}
  </>;
}

export function NeedsApproval({ work }: { work: Work }) {
  const t = useT();
  const { status, load } = work;
  const { asked, load: loadAsked } = useAsked(status ? status.agent.id : undefined);
  const actions = usePendingAction();
  const [problem, setProblem] = useState("");
  const act = (key: string, work: () => Promise<unknown>) => actions.run(key, async () => {
    setProblem("");
    try { await work(); } catch (failure) { setProblem(failure instanceof Error ? failure.message : String(failure)); }
    await Promise.all([load(), loadAsked()]);
  });
  const waiting = (asked ?? []).filter((request) => request.state === "waiting" && request.mayDecide);
  const listedRequests = waiting.map(request => request.id);
  const changes = usePendingChanges(listedRequests);
  const decide = (id: string, decision: "approve" | "decline") => act(decision + ":" + id, async () => {
    // Deciding through the linked change records the decision and answers the request in one operation.
    const change = changes.items.find(item => item.requestId === id && !item.worktreeId
      && (item.status === "pending" || item.status === "changes_requested"));
    if (!change) return callCapability(requestOperations.decide.id, { id, decision });
    if (decision === "decline") return callCapability(pendingChangeCapabilities.discard, { id: change.id });
    return callCapability(pendingChangeCapabilities.confirm, { id: change.id, fromCard: true });
  });

  return <Card className="ag-overview">
    <h1 className="ag-name">{t("copilot.nav.approvals")}</h1>
    {problem && <p className="cp-error" role="alert">{problem}</p>}
    {(status === undefined || changes.loaded === undefined) && <LoadingBar/>}
    {changes.loaded === false && <p className="cp-error" role="alert">
      {t("copilot.pending.loadFailed")} <Button onClick={changes.refresh}>{t("workspace.tryAgain")}</Button>
    </p>}
    {waiting.length > 0 && <section className="ag-section" aria-labelledby="ag-proposals">
      <h2 id="ag-proposals">{t("copilot.work.proposals")}<span className="ag-count">{waiting.length}</span></h2>
      <ul className="ag-list">{waiting.map((request) => <Proposal key={request.id} request={request} actions={actions} disabled={changes.loaded === undefined}
            onAccept={() => decide(request.id, "approve")}
            onDecline={() => decide(request.id, "decline")}/>)}</ul>
    </section>}

    <PendingChangesPanel changes={changes} listedRequests={listedRequests} compact showClear={Boolean(asked && !waiting.length)}/>
  </Card>;
}

// Show the target beside the translated action. A proposal's description can also be generic API prose.
function proposalSubject(request: WorkspaceRequest) {
  if (request.kind === "plan") return;
  const { capability, description, input } = request;
  if (capability === "drive.file.update" && input?.starred === true && description !== capability) return description;
  if (capability === "automation.flow.create" && description !== capability) return description;
  const subject = request.shown?.calendar?.title ?? input?.title ?? input?.name;
  return typeof subject === "string" ? subject : undefined;
}

/**
 * A request the person's agent asked of them (AP3): what it would do, to whom, why, and the request's own page, where
 * the same decision is made with everything it binds shown. Approving here is the same decision as there.
 */
function Proposal({ request, actions, disabled, onAccept, onDecline }: { request: WorkspaceRequest; actions: PendingAction; disabled: boolean; onAccept: () => void; onDecline: () => void }) {
  const t = useT();
  const to = request.shown?.recipients ?? request.shown?.guests ?? [];
  const description = request.description?.split(/(?<=[.!?])\s/)[0];
  const action = request.capability && capabilityLabel(t, request.capability, { input: request.input, description });
  const subject = proposalSubject(request);
  let title = action || description || t("copilot.work.openRequest");
  if (request.kind === "plan") {
    title = request.plan?.title ?? request.description ?? t("workspace.capability.ask_for_plan");
  } else if (request.capability === "automation.flow.run" && request.description?.startsWith("Run ")) {
    // Stored agent proposals carry the flow name in their title. The input only has the flow id.
    title = t("copilot.work.runFlow", { name: request.description.slice(4) });
  }
  const savesFlow = request.capability === "automation.flow.create";
  return <li className="ag-row ag-proposal" data-capability={request.capability ?? request.kind}>
    <div className="ag-text">
      {savesFlow && <span className="ag-flow-label"><Workflow size={18}/>{t("copilot.work.flowSuggestion")}</span>}
      <strong><UserText>{savesFlow && subject ? subject : title}</UserText></strong>
      {!savesFlow && subject && subject !== title && <span className="ag-detail"><UserText>{subject}</UserText></span>}
      {to.length > 0 && <span className="ag-detail">{t("copilot.work.to", { to: to.join(", ") })}</span>}
      {request.kind === "plan" && <span className="ag-detail">{t("copilot.work.planActs", { count: request.plan?.acts.length ?? 0 })}</span>}
      {request.message && <details className="ag-detail">
        <summary>{t("copilot.work.requestNote")}</summary>
        <UserText>{request.message}</UserText>
      </details>}
      {savesFlow && <FlowReview input={request.input}/>}
      {savesFlow && <span className="ag-draft-note"><CirclePause size={16}/>{t("copilot.work.approveDraft")}</span>}
      {!savesFlow && <a className="ag-link" href={requestPage(request.id)}><ExternalLink size={16}/>{t("copilot.work.openRequest")}</a>}
    </div>
    <div className="ag-buttons">
      {savesFlow && <a className="ag-link" href={requestPage(request.id)}><ExternalLink size={16}/>{t("copilot.work.openRequest")}</a>}
      <Button variant="filled" icon={Check} {...actions.button("approve:" + request.id, disabled)} onClick={onAccept}>{t(savesFlow ? "copilot.work.saveDraft" : "copilot.work.accept")}</Button>
      <Button variant="outlined" icon={X} {...actions.button("decline:" + request.id, disabled)} onClick={onDecline}>{t("copilot.work.decline")}</Button>
    </div>
  </li>;
}

function Failure({ failure, name }: { failure: FailureView; name: string }) {
  const t = useT();
  const access = failure.action?.kind === "requestAccess" ? hrefOf(failure.action.resource) : undefined;
  return <li className="ag-row ag-failure">
    <CircleAlert size={18}/>
    <div className="ag-text">
      <strong>{t(`copilot.work.failure.${failure.budgetPeriod === "month" ? "monthlyBudget" : failure.kind}`, { name, subject: failure.subject ?? "" })}</strong>
      <span className="ag-detail">{t("copilot.work.failureCount", { count: failure.count })}{failure.paused ? ` · ${t("copilot.work.paused")}` : ""}</span>
    </div>
    {access && <Button variant="filled" href={access}>{t("copilot.work.askAccess")}</Button>}
    {failure.action?.kind === "tellAdministrator" && <span className="ag-detail">{t("copilot.work.tellAdministrator")}</span>}
  </li>;
}
