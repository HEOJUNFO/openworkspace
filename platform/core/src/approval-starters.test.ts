import assert from "node:assert/strict";
import { test } from "node:test";
import { savedStarterText, starterChain, starterChoice, starterSchema, starterSummary, starterText } from "./approval-starters.ts";
import { approvalStarterTemplates, type ApprovalChainNode } from "./approvals.ts";
import { interfaceLanguages } from "./localization.ts";
import { STARTER_PACKS } from "./starter-packs.ts";

test("approval starters translate registered defaults in every language without mutating answers or routing", async () => {
  const industry = STARTER_PACKS.flatMap(pack => pack.customApprovals ?? []);
  const sources = [...approvalStarterTemplates, ...industry];
  const before = structuredClone(sources);
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US" || tag === "zh-CN") continue;
    const labels: Record<string, Record<string, string>> = (await import(`./approval-starter-locales/${tag}.ts`)).default;
    assert.deepEqual(Object.keys(labels).sort(), sources.map(item => item.slug).sort());
    for (const item of sources) {
      const { slug, formSchema, chainSpec } = item;
      const words = labels[slug];
      const check = (key: string, value?: string) => {
        assert.ok(words[key]?.trim(), [tag, slug, key].join(" "));
        assert.equal(value, words[key]);
      };
      if ("nameZh" in item) {
        const summary = starterSummary(item, tag);
        check("name", summary.name);
        check("description", summary.description);
      }
      for (const key of ["name", "description"] as const) {
        const source = item[key];
        check(key, savedStarterText(slug, key, typeof source === "string" ? source : source.en, tag));
        assert.equal(savedStarterText(slug, key, "Custom wording", tag), "Custom wording");
      }
      const localized = starterSchema(slug, formSchema, tag);
      for (const [index, field] of localized.fields.entries()) {
        const key = `field.${field.id}`;
        assert.equal(field.id, formSchema.fields[index].id);
        check(key, field.label);
        assert.equal(starterText(slug, key, "Custom wording", tag), "Custom wording");
        if (field.description) check(`${key}.description`, field.description);
        if (field.placeholder) check(`${key}.placeholder`, field.placeholder);
        for (const column of field.columns ?? []) check(`${key}.column.${column.id}`, column.label);
        assert.deepEqual(field.options, formSchema.fields[index].options);
        for (const [i, option] of (field.options ?? []).entries()) {
          const value = typeof option === "string" ? option : option.label;
          const translated = starterChoice(slug, field, value, tag);
          if (field.id === formSchema.currencyFieldId) assert.equal(translated, value);
          else check(`${key}.option.${i}`, translated);
        }
        assert.equal(starterChoice(slug, field, "Custom choice", tag), "Custom choice");
      }
      function checkNodes(nodes: ApprovalChainNode[], original: ApprovalChainNode[]) {
        for (const [i, node] of nodes.entries()) {
          const source = original[i];
          assert.equal(node.id, source.id);
          check(`node.${node.id}`, node.label);
          if (node.kind !== "branch") continue;
          assert.equal(source.kind, "branch");
          for (const [j, branch] of node.branches.entries()) {
            check(`branch.${branch.id}`, branch.label);
            assert.deepEqual(branch.when, source.branches[j].when);
            checkNodes(branch.steps, source.branches[j].steps);
          }
          checkNodes(node.defaultSteps, source.defaultSteps);
        }
      }
      checkNodes(starterChain(slug, chainSpec, tag).nodes, chainSpec.nodes);
    }
  }
  assert.deepEqual(sources, before);
});
