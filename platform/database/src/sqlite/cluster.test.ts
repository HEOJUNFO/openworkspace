import assert from "node:assert/strict";
import { test } from "node:test";
import { clusterRepositoryContract } from "@open-workspace/server-core/cluster/testing";
import { openTestDatabase } from "../testing/sqlite.ts";
import { sqliteCluster } from "./cluster.ts";
import type { SqliteDatabase } from "./database.ts";

/* The cluster in SQLite keeps the contract its memory store keeps. */

clusterRepositoryContract("sqlite", () => sqliteCluster(openTestDatabase("workspace-cluster-")));

test("sqlite: a process that says again what it serves stays in the roster meanwhile (N5)", async () => {
  const database = openTestDatabase("workspace-cluster-");
  const roles = database.prepare("SELECT role FROM cluster_endpoints ORDER BY role");
  const roster: string[] = [];
  // Another process of the machine may read the roster after any statement.
  const watched = { prepare(text: string) {
    const statement = database.prepare(text);
    return new Proxy(statement, { get(target, name) {
      const value = Reflect.get(target, name, target);
      if (typeof value !== "function") return value;
      return (...input: never[]) => {
        const answer = value.apply(target, input);
        if (name === "run") roster.push((roles.all() as { role: string }[]).map((row) => row.role).join(", "));
        return answer;
      };
    } });
  } } as unknown as SqliteDatabase;
  const store = sqliteCluster(watched);
  const entries = (["api", "collab"] as const).map((role) => ({ role, address: "10.0.0.1:3010" }));
  await store.serve("n1", "p1", entries, "ready", 10, 0);
  roster.length = 0;
  await store.serve("n1", "p1", entries, "ready", 20, 0);
  assert.deepEqual([...new Set(roster)], ["api, collab"]);
});
