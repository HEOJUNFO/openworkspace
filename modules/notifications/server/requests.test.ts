import assert from "node:assert/strict";
import { test } from "node:test";
import { requestPage } from "@open-workspace/core/request";
import type { RequestNews } from "@open-workspace/server-core/requests";
import { requestNotification } from "./requests.ts";

const news: RequestNews = {
  what: "asked", recipients: ["owner"],
  request: {
    id: "draft", key: "secretary:draft", workspace: "workspace", kind: "confirmation", state: "waiting",
    asker: { id: "owner", kind: "person", name: "Ada" }, app: { client: "agent:secretary", name: "Kiwi", grant: "" },
    capability: "chat.message.send", payload: { reviewInPlace: "/#/chat/c/team/m/draft" }, input: { text: "Unpublished proposal" },
    route: [["person:owner"]], stage: 0, lifeMs: 60_000, createdAt: 0, expiresAt: 60_000,
  },
};

test("a draft stays in Chat through its whole lifetime (AGP-031)", () => {
  for (const what of ["asked", "escalated", "approved", "declined", "cancelled", "lapsed"] as const) {
    assert.equal(requestNotification({ ...news, what }), undefined);
  }
});

test("a permission request from the same agent still reaches attention and the bell", () => {
  const notice = requestNotification({ ...news, request: { ...news.request, payload: undefined, action: "create", capability: "drive.folder.create", input: { name: "Launch" } } });
  assert.equal(notice?.link, requestPage("draft"));
  assert.equal(notice?.attention?.decision, true);
  assert.deepEqual(notice?.attention?.actions?.map(action => action.id), ["approve", "decline"]);
});

test("a change that publishes on approval opens the full comparison without quick actions", () => {
  const notice = requestNotification({ ...news, request: {
    ...news.request, app: undefined, payload: undefined, action: "applyOnApproval", capability: "knowledge.ontology.submit",
    description: "Update a definition", message: "Internal justification",
  } });
  assert.equal(notice?.link, requestPage(news.request.id));
  assert.deepEqual(notice?.attention?.actions, []);
  assert.equal(notice?.attention?.requiresDetailReview, true);
  assert.equal(notice?.attention?.canUndo, false);
  assert.equal(notice?.attention?.inboxOnly, true);
  assert.equal(notice?.expiresAt, news.request.expiresAt);
  assert.equal(JSON.stringify(notice).includes("Internal justification"), false);
});

test("the completion notice renders a business definition in the recipient's current language", () => {
  const notice = requestNotification({ ...news, what: "approved", request: {
    ...news.request, app: undefined, payload: undefined, action: "applyOnApproval", capability: "knowledge.ontology.submit",
    state: "approved", resource: { type: "knowledge.ontology", id: "org.Contract", name: "Microsoft Teams" },
    description: "更新业务定义 · Microsoft Teams", message: "Internal justification",
  } });
  assert.deepEqual(notice?.body, { id: "knowledge.definition.title", params: { name: "Microsoft Teams" } });
  assert.equal(JSON.stringify(notice).includes("Internal justification"), false);
});
