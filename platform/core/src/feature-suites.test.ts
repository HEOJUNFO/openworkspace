import assert from "node:assert/strict";
import { test } from "node:test";
import { planFeatureSuiteToggle, resolveFeatureSuites, type FeatureSuiteId } from "./feature-suites.ts";

test("Feature suite previews follow the reviewed dependency graph in both directions", () => {
  // The default catalog currently has no edges. Model two paths to a common prerequisite.
  const requires: Partial<Record<FeatureSuiteId, FeatureSuiteId[]>> = {
    "ai.operations": ["projects.core", "policies"],
    "projects.core": ["automation.flows"],
    policies: ["automation.flows"],
  };
  const snapshot = (enabled: boolean) => resolveFeatureSuites([]).map(suite => ({
    ...suite, enabled: suite.locked || enabled, requires: requires[suite.id] ?? suite.requires,
  }));
  assert.deepEqual(planFeatureSuiteToggle(snapshot(false), "ai.operations", true), [
    { suiteId: "projects.core", enabled: true },
    { suiteId: "policies", enabled: true },
    { suiteId: "automation.flows", enabled: true },
    { suiteId: "ai.operations", enabled: true },
  ]);
  assert.deepEqual(planFeatureSuiteToggle(snapshot(true), "automation.flows", false), [
    { suiteId: "automation.flows", enabled: false },
    { suiteId: "projects.core", enabled: false },
    { suiteId: "policies", enabled: false },
    { suiteId: "ai.operations", enabled: false },
  ]);
  assert.deepEqual(planFeatureSuiteToggle(resolveFeatureSuites([]), "automation.flows", false), [
    { suiteId: "automation.flows", enabled: false },
  ]);
});
