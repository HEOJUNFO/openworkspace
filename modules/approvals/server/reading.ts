import type { ApprovalsRepository, StoredApprovalRequest, StoredApprovalStep } from "./repository.ts";

/*
 * A request and its steps are two reads, and a decision may commit between them. The request then still says pending
 * while no step is active: it would be shown as waiting for nobody, and its approver refused as somebody without a
 * right instead of being told that it is decided. Such a pair is read again.
 */

export interface RequestWithSteps { request: StoredApprovalRequest; steps: StoredApprovalStep[] }

export const sameVersion = (a: StoredApprovalRequest, b: StoredApprovalRequest) =>
  a.status === b.status && a.currentStepIndex === b.currentStepIndex &&
  a.resubmissionCount === b.resubmissionCount && a.updatedAt === b.updatedAt;

const agree = ({ request, steps }: RequestWithSteps) => request.status !== "pending" || steps.some(s => s.status === "active");

export async function requestWithSteps(repository: ApprovalsRepository, workspace: string, id: string): Promise<RequestWithSteps | undefined> {
  for (;;) {
    const request = await repository.getRequest(workspace, id);
    if (!request) return undefined;
    const pair = { request, steps: await repository.listSteps(workspace, id) };
    if (agree(pair)) return pair;
    // Unchanged since, so it really is pending without an active step.
    const latest = await repository.getRequest(workspace, id);
    if (latest && sameVersion(latest, request)) return pair;
  }
}

/** The steps of a page of requests. A request can come back decided, so a filter by status is applied to the result. */
export async function requestsWithSteps(repository: ApprovalsRepository, workspace: string, requests: StoredApprovalRequest[]): Promise<RequestWithSteps[]> {
  const steps = new Map<string, StoredApprovalStep[]>(requests.map(request => [request.id, []]));
  for (const step of await repository.listStepsByRequests(workspace, [...steps.keys()])) steps.get(step.requestId)?.push(step);
  const pairs: RequestWithSteps[] = [];
  for (const request of requests) {
    const pair = { request, steps: steps.get(request.id)! };
    const settled = agree(pair) ? pair : await requestWithSteps(repository, workspace, request.id);
    if (settled) pairs.push(settled);
  }
  return pairs;
}
