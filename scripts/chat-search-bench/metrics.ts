import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import type { IncomingMessage, Server, ServerResponse } from "node:http";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { currentRequestId } from "../../apps/api/src/logs.ts";
import type { Queryable } from "../../platform/database/src/postgres/database.ts";
import type { ChatMessage } from "../../modules/chat/contracts/index.ts";
import type { ChatRepository } from "../../modules/chat/server/repository.ts";
import type { SearchReplicas } from "../../platform/server-core/src/search-replicas.ts";

type Distribution = (values: number[]) => { p50Ms: number; p95Ms: number; p99Ms: number; maxMs: number };
type Call = <T>(name: string, input: object) => Promise<T>;

// Read only the dedicated PostgreSQL service's cgroup, including its background workers.
// io.stat reports block I/O charged by the kernel, not logical reads served by the page cache.
async function postgresCounters() {
  const directory = process.env.CHAT_BENCH_PG_CGROUP;
  if (!directory) return;
  const [cpu, io] = await Promise.all([readFile(join(directory, "cpu.stat"), "utf8"), readFile(join(directory, "io.stat"), "utf8")]);
  const usage = /^usage_usec (\d+)$/m.exec(cpu);
  assert.ok(usage, "PostgreSQL cgroup must expose processor usage");
  const bytes = (field: RegExp) => Array.from(io.matchAll(field)).reduce((sum, match) => sum + Number(match[1]), 0);
  return { at: performance.now(), cpuUs: Number(usage[1]), readBytes: bytes(/\brbytes=(\d+)/g), writeBytes: bytes(/\bwbytes=(\d+)/g) };
}

async function postgresDelta(start: Awaited<ReturnType<typeof postgresCounters>>) {
  if (!start) return null;
  const end = await postgresCounters();
  assert.ok(end && end.cpuUs >= start.cpuUs && end.readBytes >= start.readBytes && end.writeBytes >= start.writeBytes);
  const elapsedMs = end.at - start.at;
  const cpuMs = (end.cpuUs - start.cpuUs) / 1000;
  return { elapsedMs, cpuMs, meanCores: cpuMs / elapsedMs, readBytes: end.readBytes - start.readBytes, writeBytes: end.writeBytes - start.writeBytes };
}

type Phase = "scope" | "candidates" | "messageLookup" | "visibility";
interface Sample {
  start: number;
  end?: number;
  details: { threadDetails: number[]; providerEventsByIds: number[] };
  spans: { phase: Phase; start: number; end: number }[];
}

function phases(sample: Sample) {
  assert.ok(sample.end, "the HTTP search must finish before collecting its timings");
  const values = { scope: 0, candidates: 0, messageLookup: 0, renderAndFilter: 0, visibility: 0, other: 0, server: sample.end - sample.start };
  let last = sample.start;
  let afterLookup = false;
  for (const span of sample.spans.sort((a, b) => a.start - b.start)) {
    // Result assembly includes eligibility, body and attachment reads, and the final role lookup.
    // The final membership and message checks overlap, so charge their union only once.
    const gap = Math.max(0, span.start - last);
    if (afterLookup) values.renderAndFilter += gap;
    else values.other += gap;
    values[span.phase] += Math.max(0, span.end - Math.max(last, span.start));
    afterLookup = span.phase === "messageLookup";
    last = Math.max(last, span.end);
  }
  values.other += sample.end - last;
  assert.ok(sample.spans.some(s => s.phase === "candidates"), "the measured request must reach the candidate provider");
  return values;
}

/** Observe the injected repository after selecting a backend. The HTTP logger supplies a distinct ID per request. */
export function observeApi(repository: ChatRepository, server: Server, replicas?: SearchReplicas) {
  let active: Map<string, Sample> | undefined;
  function track(request: IncomingMessage, response: ServerResponse) {
    if (!active || request.url !== "/workspace-api/capabilities/chat.message.search") return;
    const id = currentRequestId();
    assert.ok(id);
    const sample: Sample = { start: performance.now(), spans: [], details: { threadDetails: [], providerEventsByIds: [] } };
    active.set(id, sample);
    response.once("finish", () => { sample.end = performance.now(); });
  }
  function measure<A extends unknown[], R>(phase: Phase | keyof Sample["details"], method: (...args: A) => Promise<R>) {
    return async (...args: A) => {
      const sample = active?.get(currentRequestId() ?? "");
      if (!sample) return method.apply(repository, args);
      const start = performance.now();
      const result = await method.apply(repository, args);
      if (phase === "threadDetails" || phase === "providerEventsByIds") sample.details[phase].push(performance.now() - start);
      else sample.spans.push({ phase, start, end: performance.now() });
      return result;
    };
  }
  const { conversationMembership, activeConversationMemberships, messagesByEvents, messagesById, searchProviderEvents } = repository;
  const query = replicas?.query;
  if (replicas && query) replicas.query = measure("candidates", query.bind(replicas)) as SearchReplicas["query"];
  repository.conversationMembership = measure("scope", conversationMembership);
  const initialScope = measure("scope", activeConversationMemberships);
  const recheck = measure("visibility", activeConversationMemberships);
  repository.activeConversationMemberships = (...args) => (args[2] ? recheck : initialScope)(...args);
  repository.searchProviderEvents = measure("candidates", searchProviderEvents);
  repository.messagesByEvents = measure("messageLookup", messagesByEvents);
  repository.messagesById = measure("visibility", messagesById);
  const { threadDetails, providerEventsByIds } = repository;
  repository.threadDetails = measure("threadDetails", threadDetails);
  repository.providerEventsByIds = measure("providerEventsByIds", providerEventsByIds);
  let cpu: NodeJS.CpuUsage;
  let start: number;
  server.prependListener("request", track);
  return {
    begin() {
      assert.equal(active, undefined);
      active = new Map();
      start = performance.now();
      cpu = process.cpuUsage();
    },
    finish() {
      const { user, system } = process.cpuUsage(cpu);
      const elapsedMs = performance.now() - start;
      assert.ok(active);
      const samples = [...active.values()];
      active = undefined;
      return { samples, api: { requests: samples.length, elapsedMs, cpuMs: (user + system) / 1000 } };
    },
    close() {
      active = undefined;
      server.off("request", track);
      if (replicas && query) replicas.query = query;
      Object.assign(repository, { threadDetails, providerEventsByIds, conversationMembership, activeConversationMemberships, messagesByEvents, messagesById, searchProviderEvents });
    },
  };
}

export type ApiBatch = ReturnType<ReturnType<typeof observeApi>["finish"]>;
export interface Observer {
  begin(): void | Promise<void>;
  finish(): ApiBatch | Promise<ApiBatch>;
}

// The isolated CI database includes both APIs, both Search workers and their heartbeats.
// These are server execution counters, separate from repository time (including pool waits).
async function statements(db: Queryable) {
  const { rows: [row] } = await db.query(`SELECT sum(calls)::bigint AS calls, sum(total_exec_time) AS ms
    FROM pg_stat_statements WHERE dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
      AND query NOT LIKE '%pg_stat_statements%'`);
  return { calls: Number(row.calls), ms: Number(row.ms) };
}

export function collectMetrics(apis: Observer[], distribution: Distribution, db?: Queryable) {
  return {
    async begin() {
      const baseline = db && await statements(db);
      const start = await postgresCounters();
      await Promise.all(apis.map(api => api.begin()));
      const collect = () => Promise.all(apis.map(api => api.finish()));
      return {
        async discard() { await collect(); },
        async finish(times: number[]) {
          const batches = await collect();
          const postgres = await postgresDelta(start);
          const current = db && await statements(db);
          const sql = baseline && current && {
            callsPerPage: (current.calls - baseline.calls) / times.length, executionMsPerPage: (current.ms - baseline.ms) / times.length,
          };
          const samples = batches.flatMap(batch => batch.samples);
          assert.equal(samples.length, times.length);
          const counts = batches.map(batch => batch.api.requests);
          assert.ok(Math.max(...counts) - Math.min(...counts) <= 1, "requests must be balanced across APIs");
          const rows = samples.map(phases);
          const summary = (phase: keyof ReturnType<typeof phases>) => distribution(rows.map(row => row[phase]));
          // Nested calls can overlap one another and belong to the renderAndFilter phase.
          const detail = (key: keyof Sample["details"]) => ({
            callsPerPage: samples.reduce((n, row) => n + row.details[key].length, 0) / samples.length,
            ...distribution(samples.map(row => row.details[key].reduce((total, ms) => total + ms, 0))),
          });
          return { postgres, sql, apis: batches.map(batch => batch.api),
            assembly: { threadDetails: detail("threadDetails"), providerEventsByIds: detail("providerEventsByIds") },
            phases: {
              scope: summary("scope"), candidates: summary("candidates"), messageLookup: summary("messageLookup"),
              renderAndFilter: summary("renderAndFilter"), visibility: summary("visibility"), other: summary("other"), server: summary("server"),
            } };
        },
      };
    },
  };
}

export function startMetrics(repository: ChatRepository, server: Server, distribution: Distribution, replicas?: SearchReplicas) {
  const api = observeApi(repository, server, replicas);
  return { ...collectMetrics([api], distribution), close: api.close };
}

/** Compare identical paced writes with and without sustained cross-room searches. Keep the native tailer active in both. */
export async function writeLoad(options: {
  conversation: string; writer: Call; reader: Call; publish?: () => Promise<void>; distribution: Distribution; terms: readonly string[];
}) {
  const { conversation, writer, reader, publish, distribution, terms } = options;
  const writes = 24, writeIntervalMs = 200;
  const search = async (query: string) => (await reader<{ results: ChatMessage[] }>("chat.message.search", { query, limit: 20 })).results.map(row => row.id);
  assert.ok(terms.length > 0);
  const expected: string[][] = [];
  for (const term of terms) expected.push(await search(term));

  async function round(concurrency: number) {
    const writeMs: number[] = [], searchMs: number[] = [];
    let stopped = false, issued = 0;
    async function send() {
      let next = performance.now();
      for (let i = 0; i < writes && !stopped; i++) {
        await wait(Math.max(0, next - performance.now()));
        const text = `capacitywrite ${concurrency} ${i}`;
        const started = performance.now();
        next = started + writeIntervalMs;
        const message = await writer<ChatMessage>("chat.message.send", { conversation, text });
        writeMs.push(performance.now() - started);
        assert.equal(message.text, text);
        assert.equal(message.conversation, conversation);
      }
      stopped = true;
    }
    async function load() {
      while (!stopped) {
        const index = issued++ % terms.length;
        const started = performance.now();
        const ids = await search(terms[index]);
        searchMs.push(performance.now() - started);
        assert.deepEqual(ids, expected[index], "unrelated concurrent writes must preserve the search results");
      }
    }
    async function tail() {
      while (publish && !stopped) {
        await publish();
        await wait(200);
      }
    }
    const counters = await postgresCounters();
    const start = performance.now();
    const jobs = [send, tail, ...Array.from({ length: concurrency }, () => load)];
    const results = await Promise.allSettled(jobs.map(async job => {
      try { await job(); } catch (error) { stopped = true; throw error; }
    }));
    for (const result of results) if (result.status === "rejected") throw result.reason;
    if (publish) await publish();
    const elapsedMs = performance.now() - start;
    assert.equal(writeMs.length, writes);
    return { concurrency, elapsedMs, writeResponse: distribution(writeMs), searchRequests: searchMs.length,
      searchResponse: searchMs.length ? distribution(searchMs) : null, postgres: await postgresDelta(counters) };
  }

  return { writes, writeIntervalMs, idle: await round(0), loaded: await round(8) };
}
