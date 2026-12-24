import assert from "node:assert/strict";
import { test } from "node:test";
import { STARTER_PACKS, starterTeamScenario, type AppliedStarterPack } from "@open-workspace/core/starter-packs";
import { activeStarterMembers, demoSharing, preserveSharing, shareStatus } from "./demo-sharing.ts";
import { memoryOrganization } from "./memory.ts";

test("BP70: an older team with no active employees leaves the next team's extensions available", async () => {
  const store = memoryOrganization([], 100);
  const pack = (packId: AppliedStarterPack["packId"], memberIds: string[]): AppliedStarterPack => ({
    workspace: "default", packId, appliedBy: "owner", appliedAt: 100, status: "applied", components: ["samples"],
    resources: {
      team: { memberIds, directIds: [], eventIds: [], spaceId: packId, locale: "en-US" },
      sampleFileIds: [], departmentIds: [], orgRoleIds: [], skillIds: [], approvalTemplateIds: [], policyFileIds: [],
    },
  });
  await store.putMember("default", "sample-old", "member", "suspended", "starter-team", 100);
  await store.putMember("default", "sample-active", "member", "active", "starter-team", 200);
  const first = pack("small-team", ["sample-old"]);
  const next = pack("simulated-company", ["sample-left", "sample-active"]);
  assert.deepEqual(await activeStarterMembers(store, "default", [first, next]), [{ userId: "sample-active", position: 2 }]);
  assert.deepEqual(await activeStarterMembers(store, "default", [first]), []);
});

test("BP70: each installed team's prompt follows its administrator and resets on a new installation", async () => {
  const store = memoryOrganization([], 100);
  const demos = demoSharing(store);
  for (const pack of STARTER_PACKS) {
    if (pack.id === "blank") continue;
    for (const locale of ["en-US", "zh-CN"] as const) {
      const workspace: string = pack.id + "-" + locale;
      const { people } = starterTeamScenario(pack, locale);
      const memberIds: string[] = people.map((_, index) => "sample-" + workspace + "-" + index);
      const entry: AppliedStarterPack = {
        workspace, packId: pack.id, appliedBy: "owner", appliedAt: 100, status: "applied", components: ["samples"],
        resources: {
          team: { memberIds, directIds: [], eventIds: [], spaceId: "team-space", locale },
          sampleFileIds: [], departmentIds: [], orgRoleIds: [], skillIds: [], approvalTemplateIds: [], policyFileIds: [],
        },
      };
      await store.putStarterPack(entry);
      await demos.manage(workspace, "owner", pack.id, "team-space", "minimize");
      assert.equal(shareStatus((await store.starterPack(workspace, pack.id))!, "owner")?.prompt, "minimized");
      await demos.manage(workspace, "owner", pack.id, "team-space", "hide");
      const current = await store.starterPack(workspace, pack.id);
      assert.equal(shareStatus(preserveSharing(entry, current), "owner")?.prompt, "hidden");
      assert.equal(shareStatus(current!, "other")?.prompt, "first");
      await assert.rejects(() => demos.manage(workspace, "owner", pack.id, "old-space", "hide"), { code: "not_found" });
      const updated = structuredClone(entry);
      updated.resources.team!.spaceId = "new-space";
      assert.equal(shareStatus(preserveSharing(updated, current), "owner")?.prompt, "first");
    }
  }
});
