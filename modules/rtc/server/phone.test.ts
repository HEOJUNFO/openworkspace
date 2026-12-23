import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import { setImmediate } from "node:timers/promises";
import type { ExecutionContext } from "@open-workspace/core/context";
import type { RtcRepository } from "./repository.ts";
import { createPhone, type SettingsInput } from "./phone.ts";
import { decodeSettings, encodeSettings } from "./phone-routing.ts";
import type { EngineEvent } from "./phone-engine.ts";

const actor = (id: string, workspace = "default"): ExecutionContext => ({
  actor: { id, kind: "person", name: id }, workspace, scopes: ["read", "write"], channel: "http",
  requestId: id, role: id === "admin" ? "owner" : "member",
});
const admin = actor("admin"), ada = actor("ada");
const assignments = { enabled: true, revision: 0, retention: 7, extensions: [{ user: "admin", number: "1001" }, { user: "ada", number: "1002" }], lines: [] };
const number = "+12025550123", trunk = "office.pstn.twilio.com";
const device = "one", sdp = "browser audio offer";
function connection(): SettingsInput["lines"][number] {
  return { id: "", name: "Office", provider: "twilio", auth: "digest", username: "company", password: crypto.randomUUID(),
    transport: "udp", number: "+12025550100", server: trunk, peers: ["127.0.0.1/32"], recipient: "ada", callers: ["admin"],
    prefixes: ["+1202"], paused: false, pcma: false, maxMinutes: 30, concurrency: 1, office: false };
}

async function service(t: TestContext, installed = true, initial?: { saved: string; enabled?: boolean; failed?(): void }) {
  let time = 100, notify: (e: EngineEvent) => void = () => assert.fail("service did not start");
  const state = { enabled: initial?.enabled ?? true, mediaAllowed: true, occupied: "", removed: "", joining: "" };
  const operations: { op: string; line?: { rebind?: boolean; register: boolean; username: string; password: string } }[] = [];
  const events: object[] = [];
  const settings: Record<string, string> = initial ? { default: initial.saved } : {};
  const secrets: Record<string, string> = {};
  const history: Record<string, { at: number; value: string }> = {};
  const store = {
    async phoneSettings() { return Object.entries(settings).map(([workspace_id, settings]) => ({ workspace_id, settings })); },
    async phoneUsage() { return []; },
    async phoneOccupied(_ws: string, user: string) { return user === state.occupied; },
    async setPhoneSettings(ws: string, _revision: number, value: string) { settings[ws] = value; return true; },
    async putPhoneRecord(ws: string, user: string, id: string, at: number, value: string) { history[`${ws}/${user}/${id}`] = { at, value }; },
    async phoneRecords(ws: string, user: string, before: number) {
      return Object.entries(history).filter(([key, item]) => key.startsWith(`${ws}/${user}/`) && item.at < before).map(([, item]) => item.value);
    },
    async expirePhoneRecords(ws: string, before: number) {
      for (const [key, row] of Object.entries(history)) if (key.startsWith(ws + "/") && row.at < before) delete history[key];
    },
    async atomically<T>(work: string | ((inside: unknown) => Promise<T>), change?: (inside: unknown) => Promise<T>) {
      if (typeof work !== "string") return work(store);
      if (state.joining) state.occupied = state.joining;
      return change!(store);
    },
  };
  const phone = createPhone({
    installation: installed ? { binary: "", bind: "127.0.0.1:5060", hosts: [trunk, "sip.telnyx.com", "office.test"], sources: ["127.0.0.1/32"], media: ["127.0.0.1/32"] } : undefined,
    repository: store as unknown as RtcRepository, now: () => time,
    members: { async roles() { return { has: (id: string) => id !== state.removed, get: (id: string) => actor(id).role }; } } as never,
    enabled: async () => state.enabled, mediaAllowed: async () => state.mediaAllowed, ice: async () => [], resolve: async () => undefined,
    events: { async publish(_ctx: unknown, _kind: string, data: object) { events.push(data); } } as never,
    secrets: {
      async write(value, key = crypto.randomUUID()) { secrets[key] = value; return key; },
      async read(key) { return secrets[key]; },
    },
    launch(_config, receive) {
      notify = receive;
      return {
        async request<T>(op: string, args: object) {
          operations.push({ op, ...args });
          return { version: 2, sdp: "answer", status: 200 } as T;
        },
        close() {},
      };
    },
    failed: initial?.failed ?? (() => assert.fail("unexpected phone failure")),
  });
  await phone.open();
  t.after(() => phone.close());
  return { phone, store, operations, state, settings, events, secrets, advance(ms: number) { time += ms; },
    async signal(event: EngineEvent["event"], call: string, line = "", data?: Partial<EngineEvent>) { notify({ event, call, line, ...data }); await setImmediate(); } };
}

test("phone absence, organization membership, parent Calls switch and admin boundary", async t => {
  const absent = await service(t, false);
  assert.equal(absent.operations.length, 0);
  assert.equal((await absent.phone.read(admin)).installed, false);
  await assert.rejects(absent.phone.configure(admin, assignments, false));
  const { phone, state } = await service(t);
  await assert.rejects(phone.configure(ada, assignments, false));
  await phone.configure(admin, assignments, false);
  await phone.configure(actor("admin", "other"), assignments, false);
  assert.equal((await phone.status(actor("ada", "other"))).number, "1002");
  await assert.rejects(phone.prepare({ ...ada, role: "guest" }, "1001", device));
  const { id } = await phone.prepare(admin, "1002", device);
  const input = { action: "start", id, device, sdp } as const;
  await assert.rejects(phone.control(actor("admin", "other"), input));
  await assert.rejects(phone.control({ ...admin, channel: "cli" }, input));
  state.enabled = false;
  assert.equal((await phone.status(admin)).enabled, false);
  await assert.rejects(phone.control(admin, input));
  state.enabled = true;
  state.removed = "ada";
  await assert.rejects(phone.control(admin, input));
});

test("retention still hides and removes old calls after the executable is disabled", async t => {
  const { phone, store, advance, operations } = await service(t, false, { saved: encodeSettings(assignments) });
  await store.putPhoneRecord("default", "ada", "old", 100, JSON.stringify({ id: "old", at: 100 }));
  assert.equal((await phone.status(ada)).enabled, false);
  assert.equal((await phone.history(ada)).entries.length, 1);
  advance(8 * 86400_000);
  assert.equal((await phone.history(ada)).entries.length, 0);
  await phone.sweep();
  assert.deepEqual(await store.phoneRecords("default", "ada", 101), []);
  assert.deepEqual(operations, []);
});

test("a persisted line outside the current host policy cannot dial or receive", async t => {
  const original = await service(t);
  await original.phone.configure(admin, { ...assignments, lines: [{ ...connection(), auth: "ip" }] }, false);
  const settings = decodeSettings(original.settings.default);
  settings.lines[0].server = "removed.pstn.twilio.com";
  let failures = 0;
  const { phone, operations, signal } = await service(t, true, { saved: encodeSettings(settings), failed() { failures++; } });
  assert.equal(failures, 1);
  assert.deepEqual((await phone.status(admin)).lines, []);
  await assert.rejects(phone.prepare(admin, number, device, settings.lines[0].id));
  await signal("incoming", "external", settings.lines[0].id);
  assert.deepEqual(operations.map(o => o.op), ["init", "end"]);
  assert.equal((await phone.prepare(admin, "1002", device)).recipient, "ada");
});

test("the parent Calls switch removes and restores saved routes without changing the revision", async t => {
  const original = await service(t);
  await original.phone.configure(admin, { ...assignments, lines: [{ ...connection(), auth: "ip" }] }, false);
  const { phone, state, operations } = await service(t, true, { saved: original.settings.default, enabled: false });
  assert.deepEqual(operations.map(o => o.op), ["init"]);
  state.enabled = true;
  await phone.sweep();
  await phone.sweep();
  assert.equal((await phone.status(admin)).lines?.length, 1);
  state.enabled = false;
  await phone.sweep();
  assert.deepEqual(operations.map(o => o.op), ["init", "publish", "remove"]);
  assert.equal((await phone.read(admin)).revision, 1);
});

test("program previews, residency refusals and concurrent meeting joins never start media", async t => {
  const { phone, state, operations } = await service(t);
  await phone.configure(admin, assignments, false);
  const start = (id: string) => phone.control(admin, { action: "start", id, device, sdp });
  const preview = await phone.prepare({ ...admin, channel: "mcp" }, "1002", device);
  assert.equal(preview.recipient, "ada");
  assert.deepEqual(preview.ice, []);
  await assert.rejects(start(preview.id));
  const { id } = await phone.prepare(admin, "1002", device);
  state.mediaAllowed = false;
  await assert.rejects(start(id));
  state.mediaAllowed = true;
  state.joining = "ada";
  await assert.rejects(start(id));
  assert.equal(phone.busy("default", "admin"), undefined);
  assert.deepEqual(operations.map(o => o.op), ["init"]);
});

test("stale, expired or replayed previews never dial again, and one answer owns the media", async t => {
  const { phone, operations, advance, signal } = await service(t);
  await phone.configure(admin, assignments, false);
  const preview = async () => ({ action: "start", device, sdp, id: (await phone.prepare(admin, "1002", device)).id } as const);
  const expired = await preview();
  advance(60001);
  await assert.rejects(phone.control(admin, expired));
  const stale = await preview();
  await phone.configure(admin, { ...assignments, revision: 1 }, false);
  await assert.rejects(phone.control(admin, stale));
  const start = await preview();
  await assert.rejects(phone.control(admin, { ...start, device: "other" }));
  await phone.control(admin, start);
  await assert.rejects(phone.control(admin, start));
  const raced = await Promise.allSettled(["a", "b"].map(device => phone.control(ada, { ...start, action: "answer", device })));
  assert.equal(raced.filter(r => r.status === "fulfilled").length, 1);
  assert.equal(operations.filter(o => o.op === "start").length, 1);
  assert.equal(operations.filter(o => o.op === "answer").length, 1);
  await signal("connected", start.id);
  await signal("ended", start.id);
  await signal("ended", start.id);
  assert.equal((await phone.history(ada)).entries.length, 1);
  assert.equal((await phone.history(actor("ada", "other"))).entries.length, 0);
  assert.equal((await phone.history(ada)).entries[0].result, "ended");
  advance(8 * 86400_000);
  await phone.sweep();
  assert.equal((await phone.history(ada)).entries.length, 0);
});

test("occupied members, lost heartbeat, revocation and process failure all release the call", async t => {
  const { phone, state, advance, signal } = await service(t);
  await phone.configure(admin, assignments, false);
  const start = async () => {
    const { id } = await phone.prepare(admin, "1002", device);
    await phone.control(admin, { action: "start", id, device, sdp });
    return id;
  };
  state.occupied = "ada";
  await assert.rejects(start());
  assert.equal((await phone.history(admin)).entries[0].result, "busy");
  state.occupied = "";
  await start();
  advance(31000);
  await phone.sweep();
  assert.ok(!phone.busy("default", "ada"));
  await start();
  state.removed = "ada";
  await phone.sweep();
  assert.ok(!phone.busy("default", "admin"));
  state.removed = "";
  const id = await start();
  await signal("offline", id);
  assert.equal((await phone.status(admin)).ready, false);
  assert.ok(!phone.busy("default", "ada"));
  await assert.rejects(start());
  await phone.configure(admin, { ...assignments, revision: 1, enabled: false, terminate: true }, false);
  assert.equal((await phone.read(admin)).enabled, false);
});

test("provider presets validate without dialing and publish only the selected directions", async t => {
  for (const [provider, auth] of [["twilio", "digest"], ["twilio", "ip"], ["twilio", "both"], ["telnyx", "ip"], ["telnyx", "register"]] as const) {
    const { phone, operations, events, settings } = await service(t);
    const line = { ...connection(), provider, auth, server: provider === "twilio" ? trunk : "sip.telnyx.com" };
    const profile = { ...assignments, lines: [line] };
    await phone.configure(admin, profile, true);
    assert.deepEqual(operations.map(o => o.op), ["init"]);
    const response = await phone.configure(admin, profile, false);
    assert.ok(!JSON.stringify([settings, response, events]).includes(line.password!));
    assert.deepEqual(operations.map(o => o.op), ["init", "publish"]);
    assert.equal(operations[1].line?.register, provider === "telnyx" && auth === "register");
    assert.equal(operations[1].line?.username, auth === "ip" ? "" : line.username);
    const preview = await phone.prepare(admin, number, device);
    assert.equal(preview.from, line.number);
    assert.equal(operations.length, 2);
    await assert.rejects(phone.prepare(ada, number, device));
    await assert.rejects(phone.prepare(admin, "911", device));
    await assert.rejects(phone.prepare(admin, "+19005550202", device));
    await assert.rejects(phone.prepare(admin, "+44205550100", device));
    await phone.control(admin, { action: "start", device, id: preview.id, sdp });
    assert.equal(operations.filter(o => o.op === "start").length, 1);
    assert.equal(operations.at(-1)?.line?.password, auth === "ip" ? "" : line.password);
  }
});

test("conflicting routes, unexpected peer, weak reassignment and stale writes leave the working revision intact", async t => {
  const { phone, operations, secrets } = await service(t);
  const line = connection();
  for (const change of [{ server: "office.test" }, { auth: "register" as const }, { peers: ["10.0.0.0/8"] }]) {
    await assert.rejects(phone.configure(admin, { ...assignments, lines: [{ ...line, ...change }] }, false));
  }
  const profile = { ...assignments, lines: [line] };
  await phone.configure(admin, profile, false);
  await assert.rejects(phone.configure(actor("admin", "other"), profile, false));
  await assert.rejects(phone.configure(admin, profile, false));
  const { id } = (await phone.read(admin)).lines[0];
  const save = (values: Partial<typeof line>) => phone.configure(admin, { ...profile, revision: 1, lines: [{ ...line, id, password: "", ...values }] }, false);
  await assert.rejects(save({ username: "different" }));
  assert.equal((await phone.read(admin)).revision, 1);
  assert.equal(operations.length, 2);
  await save({ password: crypto.randomUUID() });
  assert.ok(!Object.values(secrets).includes(line.password!));
  const preview = await phone.prepare(admin, number, device);
  await phone.control(admin, { id: preview.id, device, action: "start", sdp });
  await phone.configure(admin, { ...profile, revision: 2, lines: [{ ...line, id, paused: true }] }, false);
  await assert.rejects(phone.prepare(admin, number, device));
  assert.ok(phone.busy("default", "admin"));
  await phone.configure(admin, { ...assignments, revision: 3, enabled: false, terminate: true }, false);
  assert.ok(!phone.busy("default", "admin"));
  assert.equal(operations.filter(o => o.op === "end").length, 1);
});

test("office and public numbers stay distinct and inbound-only grants no outgoing access", async t => {
  const { phone, operations, signal } = await service(t);
  const office = { ...connection(), office: true, provider: "sip" as const, server: "office.test", number: "301", prefixes: ["20"] };
  await assert.rejects(phone.configure(admin, { ...assignments, lines: [{ ...office, prefixes: ["10"] }] }, false));
  await phone.configure(admin, { ...assignments, lines: [office, { ...connection(), callers: [] }] }, false);
  assert.equal((await phone.prepare(admin, "204", device)).from, "301");
  await assert.rejects(phone.prepare(admin, number, device));
  await signal("incoming", "unknown", "unknown");
  assert.equal(operations.at(-1)?.op, "end");
  await signal("incoming", "c", (await phone.read(admin)).lines[1].id);
  assert.equal((await phone.status(ada)).call?.incoming, true);
  await phone.control(ada, { action: "decline", device, id: "c" });
  assert.equal((await phone.history(ada)).entries[0].result, "declined");
  assert.equal((await phone.history(admin)).entries.length, 0);
});

test("a successful SIP probe and a rejected destination leave the call unanswered", async t => {
  const { phone, signal, operations } = await service(t);
  const line = { ...connection(), provider: "telnyx", server: "sip.telnyx.com", auth: "register", transport: "tls", recipient: "" } as const;
  const input = { ...assignments, lines: [line] };
  await phone.configure(admin, input, false);
  const [saved] = (await phone.read(admin)).lines;
  await phone.configure(admin, { ...input, revision: 1, probe: saved.id }, true);
  const { id } = await phone.prepare(admin, number, device, saved.id);
  await phone.control(admin, { action: "start", id, device, sdp });
  await signal("failed", id, "", { status: 403, detail: "D13" });
  await signal("ended", id);
  const { health } = (await phone.read(admin)).lines[0];
  assert.equal(health.probe?.status, 200);
  assert.equal(health.failure?.status, 403);
  assert.equal(health.failure?.detail, "D13");
  assert.equal((await phone.status(admin)).call, undefined);
  const { entries } = await phone.history(admin);
  assert.equal(entries.length, 1);
  assert.equal(entries[0].result, "failed");
  assert.equal(entries[0].answered, undefined);
  assert.equal(entries[0].firstAnswered, undefined);
  assert.equal(operations.filter(o => o.op === "start").length, 1);
});

test("one registration owns several routes, with independent policies, diagnostics and no duplicate secret", async t => {
  const { phone, operations, settings, secrets, signal } = await service(t);
  const first = { ...connection(), provider: "telnyx", server: "sip.telnyx.com", auth: "register", codec: "auto" } as const;
  const initial = { ...assignments, lines: [first] };
  await phone.configure(admin, initial, false);
  const [line] = (await phone.read(admin)).lines;
  const existing = { ...first, id: line.id, password: "" };
  const other = { ...existing, id: "", connection: line.id, number: "12025550122", callers: [], recipient: "admin" };
  const update = { ...initial, revision: 1, lines: [existing, other] };
  await assert.rejects(phone.configure(admin, { ...update, lines: [existing, { ...other, connection: "foreign" }] }, false));
  await phone.configure(admin, update, false);
  assert.equal(operations.at(-1)?.line?.rebind, false);
  const saved = decodeSettings(settings.default);
  const second = saved.lines[1];
  assert.equal(Object.keys(secrets).length, 1);
  assert.equal(second.number, "+12025550122");
  assert.equal(second.secret, saved.lines[0].secret);
  assert.equal(JSON.parse(settings.default).accounts.length, 1);
  assert.equal(operations.filter(o => o.op === "publish").length, 2);
  await signal("registration", "", line.id, { ok: true, status: 200 });
  assert.equal((await phone.read(admin)).lines[1].registered, true);
  await phone.configure(admin, { ...update, revision: 2, probe: second.id }, true);
  assert.equal(operations.at(-1)?.op, "probe");
  assert.equal((await phone.read(admin)).lines[0].health.probe?.status, 200);
  assert.ok(!operations.some(o => o.op === "start"));
  await assert.rejects(phone.prepare(admin, number, device, second.id));
  await signal("incoming", "call", second.id, { codec: "opus", from: "2025550199" });
  const ringing = (await phone.status(admin)).call;
  assert.equal(ringing?.number, "+12025550199");
  assert.equal(ringing?.codec, "opus");
  assert.equal((await phone.status(ada)).call, undefined);
  await phone.control(admin, { action: "decline", id: "call", device });
  const preview = await phone.prepare(admin, "202-555-0123", device);
  assert.equal(preview.number, number);
  assert.equal((await phone.prepare(admin, "12025550123", device)).number, number);
  await phone.control(admin, { ...preview, action: "start", device, sdp });
  await signal("failed", preview.id, "", { status: 403, detail: "D60" });
  assert.equal((await phone.read(admin)).lines[0].health.failure?.detail, "D60");
  await signal("rejected", "", line.id, { status: 488, detail: "D38 private message" });
  assert.equal((await phone.read(admin)).lines[0].health.failure?.detail, undefined);
  assert.ok(!JSON.stringify(await phone.read(admin)).includes(first.password!));
  await phone.configure(admin, { ...update, revision: 2, lines: [
    { ...existing, connection: line.id }, { ...other, id: second.id, password: "replacement" },
  ] }, false);
  const [left, right] = decodeSettings(settings.default).lines;
  assert.equal(operations.at(-1)?.line?.rebind, true);
  assert.equal(left.secret, right.secret);
  assert.equal(secrets[right.secret!], "replacement");
  assert.equal((await phone.read(admin)).lines[0].registered, undefined);
});

test("national numbers follow the region, restricted numbers stay blocked, TLS is required for SDES", async t => {
  const { phone } = await service(t);
  const line = { ...connection(), region: "CN", prefixes: ["+86", "+1"], secure: true };
  await assert.rejects(phone.configure(admin, { ...assignments, lines: [line] }, false));
  const tls = { ...line, transport: "tls" as const };
  await assert.rejects(phone.configure(admin, { ...assignments, lines: [tls] }, false));
  await phone.configure(admin, { ...assignments, lines: [{ ...tls, recipient: "" }] }, false);
  for (const input of ["13800138000", "8613800138000", "008613800138000", "+8613800138000"]) {
    assert.equal((await phone.prepare(admin, input, device)).number, "+8613800138000");
  }
  // An 11-digit CN mobile can start with 180. A leading + always wins.
  assert.equal((await phone.prepare(admin, "+18004377950", device)).number, "+18004377950");
  for (const input of ["911", "19005550123", "0019005550123", "tel:1002"]) await assert.rejects(phone.prepare(admin, input, device));
});

test("a ring group has one winner, holding and transfer require the owning device", async t => {
  const { phone, operations, signal } = await service(t);
  const ben = actor("ben");
  const profile = { ...assignments, extensions: [...assignments.extensions, { number: "1003", user: "ben" }],
    lines: [{ ...connection(), group: ["ben"] }] };
  await phone.configure(admin, profile, false);
  const [route] = (await phone.read(admin)).lines;
  await signal("incoming", "a", route.id);
  await phone.control(ada, { action: "decline", id: "a", device });
  assert.equal((await phone.status(ben)).call?.id, "a");
  await signal("ended", "a");
  await signal("incoming", "b", route.id);
  const answer = { id: "b", action: "answer", sdp, device } as const;
  const results = await Promise.allSettled([ada, ben].map(ctx => phone.control(ctx, answer)));
  assert.equal(results.filter(r => r.status === "fulfilled").length, 1);
  const [winner, loser] = results[0].status === "fulfilled" ? [ada, ben] : [ben, ada];
  assert.equal((await phone.history(loser)).entries.find(row => row.id === "b")?.result, "elsewhere");
  await signal("connected", "b");
  const hold = { id: "b", device, action: "hold" } as const;
  await assert.rejects(phone.control(loser, hold));
  await assert.rejects(phone.control(winner, { ...hold, device: "other" }));
  await phone.control(winner, hold);
  assert.ok((await phone.status(winner)).call?.mine);
  await phone.control(winner, { ...hold, action: "resume" });
  await assert.rejects(phone.control(winner, { ...hold, action: "transfer", target: number }));
  await phone.control(winner, { ...hold, action: "transfer", target: "admin" });
  await assert.rejects(phone.control(winner, { ...hold, action: "end" }));
  await phone.control(admin, answer);
  await signal("connected", "b");
  assert.equal((await phone.status(admin)).call?.state, "connected");
  assert.ok(!operations.some(o => o.op === "start"));
  await phone.control(admin, { ...hold, action: "end" });
});

test("existing single-number settings keep the legacy codec and secret when saved", () => {
  const { password: _password, ...line } = connection();
  const old = { ...assignments, lines: [{ ...line, id: "did", pcma: true, secret: "key" }] };
  const saved = encodeSettings(decodeSettings(JSON.stringify(old)));
  const [roundtrip] = decodeSettings(saved).lines;
  assert.equal(roundtrip.connection, "did");
  assert.equal(roundtrip.secret, "key");
  assert.equal(roundtrip.codec, "pcma");
  assert.equal(roundtrip.recipient, "ada");
});

test("an extension transfer changes both participants without creating another call", async t => {
  const { phone, signal, operations } = await service(t);
  const ben = actor("ben");
  await phone.configure(admin, { ...assignments, extensions: [...assignments.extensions, { user: "ben", number: "1003" }] }, false);
  const { id } = await phone.prepare(admin, "1002", device);
  await phone.control(admin, { id, action: "start", sdp, device });
  await phone.control(ada, { id, action: "answer", sdp, device });
  await signal("connected", id);
  await phone.control(admin, { id, action: "transfer", device, target: "ben" });
  assert.equal((await phone.status(admin)).call, undefined);
  assert.equal((await phone.status(ben)).call?.number, "1002");
  assert.equal((await phone.status(ada)).call?.number, "1003");
  await phone.control(ben, { id, action: "answer", sdp, device });
  await signal("connected", id);
  await phone.control(ada, { id, action: "end", device });
  assert.equal((await phone.history(admin)).entries[0].result, "transferred");
  assert.equal(operations.filter(o => o.op === "start").length, 1);
});
