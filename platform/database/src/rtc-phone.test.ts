import assert from "node:assert/strict";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { databaseKinds, openWorkspaceDatabase } from "./open.ts";
import { removeTestDirectory } from "./testing/directory.ts";
import { startTestPostgres } from "./testing/postgres.ts";

for (const engine of databaseKinds) {
  test(`${engine} phone settings fence old writes, and usage counts connected seconds per direction once`, async () => {
    const directory = await mkdtemp(join(tmpdir(), "workspace-phone-"));
    const pg = engine === "postgres" ? await startTestPostgres() : undefined;
    try {
      const db = await openWorkspaceDatabase(engine, { directory, url: await pg?.database() });
      try {
        await db.accounts.putUser({ id: "owner", name: "Owner" }, 1);
        await db.organization.putOrganization({ id: "other", name: "Other", joinPolicy: "invitation", createdAt: 1, createdBy: "owner" });
        const { rtc } = db;
        assert.ok(await rtc.setPhoneSettings("default", 0, "{}"));
        assert.ok(!await rtc.setPhoneSettings("default", 0, "{}"));
        assert.ok(await rtc.setPhoneSettings("default", 1, "{}"));
        assert.ok(await rtc.setPhoneSettings("other", 0, "{}"));
        assert.equal((await rtc.phoneSettings()).length, 2);
        const row = { line: "office", incoming: true, revision: 2 };
        await rtc.putPhoneRecord("default", "ada", "c", 100, JSON.stringify(row));
        await rtc.putPhoneRecord("default", "ada", "c", 100, JSON.stringify({ ...row, answered: 160, ended: 10160, secondary: true }));
        await rtc.putPhoneRecord("default", "grace", "c", 100, JSON.stringify({
          ...row, firstAnswered: 160, answered: 10160, ended: 35160, incoming: false, originIncoming: true,
        }));
        const rejected = JSON.stringify({
          ...row, incoming: false, ended: 4210, result: "failed", diagnostic: { status: 403, detail: "D13" },
        });
        await rtc.putPhoneRecord("default", "ada", "d", 110, rejected);
        await rtc.putPhoneRecord("default", "ada", "e", 200, "{}");
        assert.deepEqual(await rtc.phoneRecords("default", "other", 300, 5), []);
        assert.deepEqual(await rtc.phoneRecords("other", "ada", 300, 5), []);
        assert.deepEqual(await rtc.phoneRecords("default", "ada", 300, 1), ["{}"]);
        assert.deepEqual(await rtc.phoneRecords("default", "ada", 200, 1), [rejected]);
        const rows = await rtc.phoneUsage("default", 80);
        assert.equal(rows.length, 2);
        assert.deepEqual(rows.find(r => r.incoming), { ...row, latest: 160, calls: 1, seconds: 35 });
        const outgoing = rows.find(r => !r.incoming);
        assert.equal(outgoing?.calls, 1);
        assert.equal(outgoing?.seconds, 0);
        assert.equal(outgoing?.latest, undefined);
        await rtc.expirePhoneRecords("default", 105);
        assert.equal((await rtc.phoneUsage("default", 0)).length, 1);
        assert.equal(await rtc.phoneOccupied("default", "ada"), false);
      } finally { await db.close(); }
    } finally {
      await pg?.stop();
      await removeTestDirectory(directory);
    }
  });
}
