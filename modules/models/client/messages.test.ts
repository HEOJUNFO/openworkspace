import assert from "node:assert/strict";
import { test } from "node:test";
import {
  LEARNING_CAPTURE_MODES, LEARNING_DATASET_KINDS, LEARNING_EXPORT_TARGETS, LEARNING_EVALUATION_STATUSES,
  LEARNING_EXPORT_STATUSES, LEARNING_RELEASE_STATUSES, LEARNING_ROLLOUT_STATUSES, LEARNING_SAMPLE_REVIEW_STATUSES,
} from "@open-workspace/core/learning";
import { interfaceLanguages } from "@open-workspace/core/localization";
import {
  AI_RELEASE_STATUSES, LEARNING_PROPOSAL_STATUSES, RELEASE_ROLLOUT_STATUSES, TRAINED_ASSET_STATUSES,
} from "@open-workspace/core/process-ops";
import { argumentsOf, compareCatalogs, formatMessage, loadMessageRuntime } from "@open-workspace/intl/messages";
import english from "./messages.ts";
import catalog from "./messages.zh-CN.ts";

const chinese: Record<string, string> = catalog;

test("model catalogs preserve provider names, endpoints, process names and count forms in every language (GLB-021)", async () => {
  await loadMessageRuntime();
  const process = "Northstar Meridian / {cases} & QA";
  for (const { tag } of interfaceLanguages) {
    const messages: Record<string, string> = tag === "en-US" ? english : tag === "zh-CN" ? chinese
      : (await import(`./locales/${tag}.ts`)).default;
    assert.equal(messages["models.preset.openai.name"], "OpenAI", tag);
    assert.equal(messages["models.learning.target.huggingface"], "Hugging Face", tag);
    assert.ok(messages["models.setup.speech.customModelIdHint"].includes("/audio/transcriptions"), tag);
    assert.ok(messages["models.processes.standards.format.ocel2_sqlite"].includes("OCEL 2.0 SQLite"), tag);
    const counts = [0, 1, 2, 25];
    const summaries = counts.map(count => {
      const setup = formatMessage(tag, messages["models.setup.features.confirm"], { count });
      assert.doesNotMatch(setup, /[{}#]/, tag);
      const imported = formatMessage(tag, messages["models.processes.standards.importDone"], {
        process, cases: count, events: count + 1, objects: count + 2,
      });
      assert.ok(imported.includes(process), tag);
      assert.doesNotMatch(imported.replace(process, ""), /[{}#]/, tag);
      return setup;
    });
    assert.equal(new Set(summaries).size, counts.length, tag);
  }
});

test("model setup, learning and release summaries use the right count forms (GLB-021)", async () => {
  await loadMessageRuntime();
  for (const count of [0, 1, 2]) {
    const params = {
      count, name: "QA", version: 3, total: count, cost: "$0", captured: count, simulated: 0, acc: 80,
      intercepted: count, failed: count, purged: count, affected: count, calls: count, quality: 90, confirmed: count, pairs: count,
      bytes: count, fileName: "qa.json", process: "QA", cases: count, events: count, objects: count, decisions: count, evidence: count,
    };
    const label = (key: keyof typeof english) => formatMessage("en-US", english[key], params);
    const suffix = count === 1 ? "" : "s";
    const people = count === 1 ? "1 person" : count + " people";
    assert.equal(label("models.setup.features.confirm"), `Turn on ${count} feature${suffix}`);
    assert.equal(formatMessage("zh-CN", chinese["models.setup.features.confirm"], params), `开启 ${count} 项功能`);
    assert.equal(label("models.learning.releaseBuilt"), `Built release v3 with ${count} de-identified sample${suffix}.`);
    assert.equal(label("models.learning.fewerThanPeople"), "Fewer than " + people);
    assert.equal(label("models.learning.cohortPeople"), "QA, " + people);
    assert.equal(label("models.feedback.suppressed"), `Hidden (fewer than ${people})`);
    assert.equal(label("models.learning.proposalsScanned"), `Scanned confirmed work: ${count} new proposal${suffix}.`);
    assert.equal(label("models.learning.readinessSamples"), `${count} confirmed sample${suffix} · ${count} preference pair${suffix}`);
    assert.ok(label("models.releases.budgetPreview").includes(`across ${count} case${suffix} (`));
    assert.ok(label("models.releases.guardrailsBreached").includes(count === 1 ? "1 rollout was" : count + " rollouts were"));
    assert.equal(label("models.releases.replayPassedSummary"), `80% (passed, ${count} case${suffix})`);
    assert.equal(label("models.releases.replayFailedSummary"), `80% (failed, ${count} case${suffix})`);
    assert.equal(label("models.processes.stepsCount"), `${count} step${suffix}`);
    assert.equal(label("models.processes.aiTaskSummary"), `${count} call${suffix} · $0 total · 90% quality`);
    for (const key of ["models.roles.replayFirstPassed", "models.releases.replayPassed"] as const) {
      assert.ok(label(key).includes(`${count} side effect${suffix} stubbed`));
    }
    for (const key of ["models.roles.replayFirstFailed", "models.releases.replayFailed"] as const) {
      assert.ok(label(key).includes(`${count} case${suffix} regressed`));
    }
    assert.equal(label("models.mine.erasureRequested"), `Erasure recorded: ${count} raw capture${suffix} purged, ${count} release${suffix} affected.`);
    assert.equal(label("models.processes.standards.exportReady"), `Export ready: qa.json (${count} byte${suffix})`);
    assert.equal(label("models.processes.standards.exportCounts"),
      `${count} event${suffix} · ${count} object${suffix} · ${count} case${suffix} · ${count} decision${suffix} · ${count} evidence item${suffix}`);
    assert.equal(label("models.processes.standards.importDone"), `Imported "QA" (${count} case${suffix}, ${count} event${suffix}, ${count} object${suffix}).`);
  }
});

test("model administration labels cover the published status, dataset and target codes", () => {
  const labels = {
    "models.state": [
      ...LEARNING_RELEASE_STATUSES, ...LEARNING_SAMPLE_REVIEW_STATUSES, ...LEARNING_EXPORT_STATUSES,
      ...LEARNING_EVALUATION_STATUSES, ...LEARNING_ROLLOUT_STATUSES, ...AI_RELEASE_STATUSES,
      ...LEARNING_PROPOSAL_STATUSES, ...RELEASE_ROLLOUT_STATUSES, ...TRAINED_ASSET_STATUSES,
    ],
    "models.learning.kind": LEARNING_DATASET_KINDS,
    "models.learning.mode": LEARNING_CAPTURE_MODES,
    "models.learning.target": LEARNING_EXPORT_TARGETS,
  };
  for (const [prefix, values] of Object.entries(labels)) {
    for (const code of values) {
      const key = `${prefix}.${code}`;
      assert.ok(key in english && chinese[key], key);
    }
  }
  assert.equal(chinese["models.learning.target.huggingface"], "Hugging Face");
  assert.equal(chinese["models.learning.target.s3"], "S3");
});

test("The AI models pages' Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // Page names, model uses and speech options keep their English with their registry declarations.
  // Each module's AI feature labels live in that module's own catalog.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^models\.(admin|app)\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});
