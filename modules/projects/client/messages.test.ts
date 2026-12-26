import assert from "node:assert/strict";
import { test } from "node:test";
import { projectCommunicationKinds } from "@open-workspace/client-core/project-communication";
import { taskStates } from "@open-workspace/core/task";
import { GOAL_REPORT_FORMATS, PROJECT_STATES } from "@open-workspace/core/projects";
import { approvalRequestStatuses, approvalStepStatuses } from "@open-workspace/core/approvals";
import { argumentsOf, compareCatalogs } from "@open-workspace/intl/messages";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

test("every supported project communication source has a label in both languages", () => {
  for (const kind of projectCommunicationKinds) {
    const id = `projects.communication.kind.${kind}` as const;
    assert.ok(english[id], id);
    assert.ok(chinese[id], id);
  }
});

test("each approval state, step and inbox filter has a label in both languages", () => {
  const labels = [
    ...approvalRequestStatuses.map(status => `projects.approval.state.${status}` as const),
    ...approvalStepStatuses.map(status => `projects.approval.step.${status}` as const),
    ...(["all", "mine", "others", "closed"] as const).map(name => `projects.approval.filter.${name}` as const),
  ];
  for (const id of labels) {
    assert.ok(english[id], id);
    assert.ok(chinese[id], id);
  }
});

test("linked project, workflow, run and retrospective labels exist in both languages", () => {
  const labels = [
    ...[...PROJECT_STATES, "enabled" as const, "disabled" as const].map(status => `projects.panel.status.${status}` as const),
    ...[...taskStates, "suppressed" as const].map(state => `projects.panel.run.${state}` as const),
    ...GOAL_REPORT_FORMATS.map(format => `projects.retro.format.${format}` as const),
    ...(["tasks", "files", "meetings", "approvals", "findings"] as const).map(kind => `projects.retro.totals.${kind}` as const),
  ];
  for (const id of labels) {
    assert.ok(english[id], id);
    assert.ok(chinese[id], id);
  }
});

test("Projects's Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  for (const field of ["name", "description"] as const) {
    const key = `projects.app.projects.${field}` as const;
    assert.ok(chinese[key], key);
  }
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // The others translate texts whose English is kept in code: the app's name and what it does.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^projects\.(app|kind|template|menu|widget)\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});
