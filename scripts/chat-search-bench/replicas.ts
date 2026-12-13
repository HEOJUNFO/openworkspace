import assert from "node:assert/strict";
import { spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { copyFile, readdir, readFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join } from "node:path";
import type { TestContext } from "node:test";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { joinCluster, runCluster } from "../../apps/api/src/cluster-cli.ts";
import { PAGE, type accountsServer } from "../../apps/api/src/testing.ts";
import { openBlobStores } from "../../connectors/storage/index.ts";
import type { ChatMessage } from "../../modules/chat/contracts/index.ts";
import type { ChatRepository } from "../../modules/chat/server/repository.ts";
import { HEARTBEAT_MS, type ClusterView } from "../../platform/core/src/cluster.ts";
import { readConfig } from "../../platform/server-core/src/config.ts";
import { writeLoad, type ApiBatch, type Observer } from "./metrics.ts";
import { expectedIds, searchTerms, type ChatFixture } from "./fixture.ts";

type Call = <T>(name: string, input: object) => Promise<T>;
type Api = Awaited<ReturnType<typeof accountsServer>>;
const report = (record: object) => console.log(JSON.stringify(record));
const apiPair = process.env.CHAT_BENCH_API_PAIR === "1";
export const replicaBackends = apiPair ? ["api-1", "api-2"] as const : ["search-1", "search-2"] as const;
type ServingApi = Observer & { read: Call; stop(): Promise<void> };
const main = fileURLToPath(new URL("../../apps/api/src/main.ts", import.meta.url));
const elapsed = (start: number) => Math.round(performance.now() - start);

function freePort() {
  return new Promise<number>((resolve, reject) => {
    const server = createServer().once("error", reject).listen(0, "127.0.0.1", () => {
      const { port } = server.address() as { port: number };
      server.close(() => resolve(port));
    });
  });
}

// The cluster requires a shared object store. Copy the snapshot's one validated PNG into the usual test store.
export async function prepareCluster(t: TestContext, data: string, url: string, restored: boolean) {
  const { startS3StandIn, STAND_IN_KEY } = await import(new URL("../../tests/support/s3-server.mjs", import.meta.url).href);
  const objects = await startS3StandIn();
  t.after(() => objects.close());
  const settings = {
    WORKSPACE_STORAGE: "s3", WORKSPACE_S3_FORCE_PATH_STYLE: "true", WORKSPACE_S3_ENDPOINT: String(objects.url), WORKSPACE_S3_BUCKET: "workspace",
    WORKSPACE_S3_ACCESS_KEY_ID: String(STAND_IN_KEY.accessKeyId), WORKSPACE_S3_SECRET_ACCESS_KEY: String(STAND_IN_KEY.secretAccessKey),
    WORKSPACE_ROLES: "api", WORKSPACE_SEARCH_ENGINE: "replicas", PORT: String(await freePort()),
  };
  const env = { ...settings, WORKSPACE_DATA: data, WORKSPACE_URL: PAGE, WORKSPACE_AUTH: "oidc", WORKSPACE_DATABASE: "postgres", WORKSPACE_DATABASE_URL: url };
  if (restored) {
    const { stores } = openBlobStores(readConfig(env).storage, data);
    try {
      const keys = await readdir(join(data, "blobs"));
      assert.equal(keys.length, 1);
      const blob = await stores.area("blobs").begin(keys[0]);
      await blob.write([await readFile(join(data, "blobs", keys[0]))], { final: true });
      await blob.commit();
    } finally { await stores.close(); }
  }
  const terminal = { out: () => {}, err: () => {}, fetch };
  assert.equal(await runCluster(["init", "--address", "127.0.0.1:" + await freePort(), "--name", "api"], env, terminal), 0);
  return { settings, run, backends: replicaBackends };
}

async function run(api: Api, address: string, repository: ChatRepository, owner: Call, readerAt: (address: string) => Call, fixture: ChatFixture,
  measure: (backend: typeof replicaBackends[number], apis?: ServingApi[]) => Promise<void>, distribution: Parameters<typeof writeLoad>[0]["distribution"]) {
  const reader = readerAt(address);
  const servingReaders: Call[] = [];
  await api.database.accounts.addAdministrator("operator@example.com", Date.now());
  const admin = await api.person("operator", "admin", "default", 7 * 86400_000);
  await api.database.accounts.claimAdministrator("operator@example.com", "operator");
  const capability = async <T>(id: string, input: object) => {
    const reply = await api.capability(id, input, admin);
    assert.equal(reply.status, 200, id);
    return reply.body as T;
  };
  const { version, features } = await capability<ClusterView>("workspace.cluster.get", {});
  const children = new Set<ChildProcess>();
  async function stop(child: ChildProcess) {
    if (child.exitCode !== null || child.signalCode) return;
    const done = once(child, "exit");
    child.kill("SIGKILL");
    await done;
  }
  async function register(name: string, role: "search" | "api") {
    const data = join(api.data, name);
    const { token } = await capability<{ token: string }>("workspace.cluster.token.create", { roles: [role] });
    const { node } = await joinCluster({ name, url: address, token, roles: [role], address: "127.0.0.1:" + await freePort(), data, version, features });
    return { data, node };
  }
  async function launch(name: string, role: "search" | "api", data: string) {
    const port = await freePort();
    const entry = role === "api" ? fileURLToPath(new URL("./api.ts", import.meta.url)) : main;
    const child = spawn(process.execPath, [entry], { env: {
      PATH: process.env.PATH, SystemRoot: process.env.SystemRoot, WORKSPACE_DATA: data, WORKSPACE_ROLES: role,
      WORKSPACE_MODULES: "organization,authorization,admin,files,drive,chat", HOST: "127.0.0.1", PORT: String(port),
    }, stdio: ["ignore", "ignore", "inherit", "ipc"] });
    children.add(child);
    child.once("exit", () => children.delete(child));
    const ready = once(child, "message", { signal: AbortSignal.timeout(90_000) });
    const exited = once(child, "exit").then(() => { throw new Error(name + " exited at startup"); });
    assert.equal((await Promise.race([ready, exited]))[0], "ready");
    return { child, port };
  }
  async function serve(name: string): Promise<ServingApi> {
    const { data } = await register(name, "api");
    const { child, port } = await launch(name, "api", data);
    const command = async (action: "begin" | "finish") => {
      assert.ok(children.has(child), name + " stopped");
      const reply = once(child, "message", { signal: AbortSignal.timeout(15_000) });
      child.send(action);
      return (await reply)[0];
    };
    report({ event: "api_ready", name, pid: child.pid });
    return {
      read: readerAt("http://127.0.0.1:" + port),
      stop: () => stop(child),
      async begin() { assert.equal(await command("begin"), "started"); },
      async finish(): Promise<ApiBatch> { return command("finish"); },
    };
  }
  async function enroll(name: string) {
    const { data, node } = await register(name, "search");
    const record = () => api.database.cluster.node(node);
    async function fresh(since: number, child: ChildProcess) {
      let next = 30_000;
      for (;;) {
        const row = await record();
        assert.ok(row && row.state === "active" && children.has(child), name + " stopped");
        const { chatReady, chatIndexed, chatPending } = row.load;
        if ((row.heartbeatAt ?? 0) > since && row.load.searchQueries != null) assert.ok(chatIndexed != null, "Chat indexing metrics must be published");
        if ((row.heartbeatAt ?? 0) > since && chatReady && chatPending === 0 && (chatIndexed ?? 0) >= fixture.perRoom * fixture.conversations.length) return row.load;
        const ms = Date.now() - since;
        if (ms >= next) { report({ event: "indexing", name, ms, chatIndexed, chatPending }); next += 30_000; }
        assert.ok(ms < 90 * 60_000, name + " failed to catch up");
        await wait(250);
      }
    }
    return async () => {
      const since = Date.now();
      const { child } = await launch(name, "search", data);
      const load = await fresh(since, child);
      report({ event: "replica_ready", name, elapsedMs: Date.now() - since, load });
      return { stop: () => stop(child), refresh: (at: number) => fresh(at, child) };
    };
  }
  let sql = 0;
  const original = repository.searchProviderEvents;
  repository.searchProviderEvents = (...args) => { sql++; return original.apply(repository, args); };
  const search = async (query: string, read = reader) =>
    (await read<{ results: ChatMessage[] }>("chat.message.search", { query, limit: 20 })).results.map(row => row.id);
  async function verifyVisibility(query: string, expected: string[]) {
    for (const read of [reader, ...servingReaders]) assert.deepEqual(await search(query, read), expected);
  }
  const common = expectedIds(fixture, searchTerms.common);
  // A very fast restart may finish before the API's failed-peer cooldown expires.
  async function untilRemote() {
    const deadline = performance.now() + 2 * HEARTBEAT_MS;
    for (;;) {
      const fallback = sql;
      assert.deepEqual(await search(searchTerms.common), common);
      if (sql === fallback) return;
      assert.ok(performance.now() < deadline, "the API must resume remote queries");
      await wait(250);
    }
  }
  try {
    const launchA = await enroll("search-a");
    const a = await launchA();
    if (!apiPair) await measure("search-1");
    const before = await a.refresh(Date.now());
    if (!apiPair) assert.ok(before.searchQueries && sql === 0, "single-node measurements must use the search node");
    const launchB = await enroll("search-b");
    const b = await launchB();
    let previous = [before.searchQueries ?? 0, 0];
    async function verifyRouting(backend: string) {
      const at = Date.now();
      const loads = await Promise.all([a.refresh(at), b.refresh(at)]);
      const totals = loads.map(load => load.searchQueries ?? 0);
      const queries = totals.map((n, i) => n - previous[i]);
      report({ event: "routing", backend, single: before.searchQueries, pair: queries, sql });
      assert.ok(queries.every(n => n > 0) && sql === 0, "both nodes must serve queries with no database fallback");
      previous = totals;
    }
    if (apiPair) {
      assert.equal(process.env.GITHUB_ACTIONS, "true");
      for (const [round, version] of ["before", "after", "before", "after"].entries()) {
        // Only switch in the disposable runner while both serving processes are stopped.
        // The database, native bindings, Search processes and driver stay up throughout.
        for (const path of ["modules/chat/server/forward-origins.ts","modules/chat/server/index.ts","modules/chat/server/memory.ts","modules/chat/server/polls.ts","modules/chat/server/repository.ts","modules/chat/server/service.ts","modules/chat/server/surveys.ts","modules/chat/server/testing.ts","platform/database/src/postgres/chat.ts","platform/database/src/schema/chat.ts"]) {
          await copyFile(path + "." + version, path);
        }
        report({ event: "paired", version, round });
        const first = await serve("api-a-" + round);
        await measure("api-1", [first]);
        await verifyRouting("api-1");
        const second = await serve("api-b-" + round);
        await measure("api-2", [first, second]);
        await verifyRouting("api-2");
        if (round === 3) servingReaders.push(first.read, second.read);
        else await Promise.all([first.stop(), second.stop()]);
      }
    } else {
      await measure("search-2");
      await verifyRouting("search-2");
    }

    const { id: control } = await owner<{ id: string }>("chat.conversation.create", { kind: "space", name: "Failover probes", people: ["reader"] });
    if (process.env.CHAT_BENCH_REPLICA_WRITES === "1") {
      // Measure the cost of the freshness check separately from the read-only matrix.
      const baseline = Date.now();
      await Promise.all([a.refresh(baseline), b.refresh(baseline)]);
      const beforeWrites = sql;
      const load = await writeLoad({ conversation: control, writer: owner, reader, distribution,
        terms: [searchTerms.common, searchTerms.rare, searchTerms.absent] });
      report({ event: "replica_writes", fallbackCalls: sql - beforeWrites, ...load });
    }
    const send = (text: string) => owner<ChatMessage>("chat.message.send", { conversation: control, text });
    const recalled = await send("recallsearchprobe"), revoked = await send("revokesearchprobe");
    const written = Date.now();
    await Promise.all([a.refresh(written), b.refresh(written)]);
    await verifyVisibility(recalled.text, [recalled.id]);
    await verifyVisibility(revoked.text, [revoked.id]);
    const killed = performance.now();
    const initial = sql;
    await a.stop();
    const firstSuccess = await search(searchTerms.common);
    assert.deepEqual(firstSuccess, common);
    const firstSuccessMs = elapsed(killed);
    await Promise.all(Array.from({ length: 8 }, async () => assert.deepEqual(await search(searchTerms.common), common)));
    report({ event: "failover", firstSuccessMs, nineRequestsMs: elapsed(killed), sql: sql - initial });
    assert.equal(sql, initial, "the remaining replica must answer after SIGKILL");

    await owner("chat.message.remove", { conversation: control, message: recalled.id });
    await verifyVisibility(recalled.text, []);
    await owner("chat.member.remove", { conversation: control, user: "reader" });
    await verifyVisibility(revoked.text, []);
    const added = await owner<ChatMessage>("chat.message.send", { conversation: fixture.conversations[0], text: "searchcatchupprobe" });
    const restart = performance.now();
    const recovered = await launchA();
    await b.stop();
    await untilRemote();
    const after = sql;
    assert.deepEqual(await search(added.text), [added.id]);
    await verifyVisibility(recalled.text, []);
    await verifyVisibility(revoked.text, []);
    assert.equal(sql, after, "the recovered node must serve the missed writes itself");
    report({ event: "recovered", checkedApis: servingReaders.length || 1, restartToVerifiedMs: elapsed(restart), catchup: true, recalled: "hidden", revoked: "hidden" });

    await recovered.stop();
    const outage = performance.now();
    assert.deepEqual(await search(searchTerms.common), common);
    assert.ok(sql > after, "without replicas the API must fall back to SQL");
    report({ event: "all_down", databaseMs: elapsed(outage), fallbackCalls: sql - after });
    await launchB();
    await untilRemote();
    assert.deepEqual(await search(added.text), [added.id]);
    report({ event: "service_restored", elapsedMs: elapsed(outage) });
  } finally {
    repository.searchProviderEvents = original;
    await Promise.all(Array.from(children, stop));
  }
}
