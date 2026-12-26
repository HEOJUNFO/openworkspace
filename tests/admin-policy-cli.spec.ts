import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "@playwright/test";
import { call, closeAccounts, prepareAccounts, workIn } from "./support/accounts";
import { cli, signInCli } from "./support/cli";

test("Admin reads agree with the browser and a terminal without write access cannot change the organization", async ({ browser }) => {
  test.setTimeout(130_000);
  const pages = await prepareAccounts(browser);
  const [owner] = pages;
  const home = mkdtempSync(join(tmpdir(), "workspace-admin-reader-"));
  try {
    const workspace = await call<{ id: string }>(owner, "organization.organization.create", { name: "Terminal " + Date.now() });
    await workIn(owner, workspace.id);
    await signInCli(home, owner, undefined, ["login", "--scope", "read administer"]);

    const cases: [string, string, object, string, object][] = [
      ["05", "notifications.notice.list", {}, "notifications.notice.send", {
        audience: { kind: "organization" }, title: "Unapproved", text: "Must never arrive.", channels: ["bell"],
      }],
      ["07", "workspace.module.list", {}, "workspace.module.turn", { module: "office", on: false }],
      ["30", "admin.indexing.get", { module: "drive" }, "admin.indexing.change", { module: "drive", enabled: false, expectedVersion: 0 }],
      ["42", "admin.setting.list", { scope: "organization" }, "admin.setting.change", { key: "identity.sessionMaxHours", value: 12, expectedVersion: 0 }],
      ["54", "organization.trusteddomain.list", {}, "admin.setting.change", { key: "organization.trustedDomainsOnly", value: true, expectedVersion: 0 }],
      ["58", "identity.transport.get", {}, "admin.setting.change", { key: "identity.requireEncryptedConnections", value: true, expectedVersion: 0 }],
      ["68", "admin.featureSuites.list", {}, "admin.featureSuites.set", { suiteId: "projects.core", enabled: false }],
      ["91", "notifications.attention.kinds", {}, "admin.setting.change", {
        key: "notifications.attention.kindOverrides", value: ["identitynotices.bot.revoked:P0:10"], expectedVersion: 0,
      }],
    ];
    const settings = () => call(owner, "admin.setting.list", { scope: "organization" });
    const initial = await settings();
    for (const [id, read, query, write, change] of cases) {
      const before = await call(owner, read, query);
      const result = cli(home, "call", read, JSON.stringify(query));
      const status = await result.ended;
      expect(status, read).toBe(0);
      expect(JSON.parse(result.output()), read).toEqual(before);
      const refused = cli(home, "call", write, JSON.stringify(change), "--no-wait");
      expect(await refused.ended, id + " " + write).toBe(4);
      expect(refused.errors()).toMatch(/forbidden:/);
      expect(await call(owner, read, query), id).toEqual(before);
      expect(await settings(), id).toEqual(initial);
    }

    const apps = await call<{ grant: string; name: string }[]>(owner, "identity.app.list");
    const grant = apps.find(item => item.name === "Open Workspace CLI")!.grant;
    await call(owner, "identity.app.revoke", { grant });
    const after = cli(home, "call", "admin.featureSuites.list");
    expect(await after.ended).toBe(3);
  } finally {
    rmSync(home, { recursive: true, force: true });
    await closeAccounts(pages);
  }
});
