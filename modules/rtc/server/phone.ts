import { randomUUID } from "node:crypto";
import { readFile } from "node:fs/promises";
import { rootCertificates } from "node:tls";
import { publicNumber, starterExtension, type PhoneCodec } from "@open-workspace/core/phone";
import { lookup } from "node:dns/promises";
import { SYSTEM_ACTOR, type ExecutionContext } from "@open-workspace/core/context";
import { administers } from "@open-workspace/core/organization";
import type { Memberships } from "@open-workspace/server-core/memberships";
import type { SecretStore } from "@open-workspace/server-core/config/secrets";
import type { Events } from "@open-workspace/server-core/events";
import type { IceServer } from "@open-workspace/core/call";
import type { RtcRepository } from "./repository.ts";
import { unavailable, type EngineEvent, type PhoneEngine } from "./phone-engine.ts";
import { account, connections, codecOf, decodeSettings, encodeSettings, keyOf, recipients, regionOf, conflict, denied, emptySettings, invalid, resolveNumber, validateLine, type Destination, type Installation, type Line, type Settings } from "./phone-routing.ts";

interface Ports {
  installation?: Installation;
  repository: RtcRepository;
  members?: Memberships;
  secrets?: SecretStore;
  events: Pick<Events, "publish">;
  resolve?(host: string): Promise<unknown>;
  now(): number;
  enabled(workspace: string): Promise<boolean>;
  mediaAllowed(context: ExecutionContext, call?: string): Promise<boolean>;
  ice(id: string): Promise<IceServer[]>;
  launch(installation: Installation, notify: (event: EngineEvent) => void): PhoneEngine;
  failed(): void;
}

type Temporary = ReadonlyMap<string, number | undefined>;
interface Call extends Destination {
  grants?: ReadonlyMap<string, number>;
  id: string;
  workspace: string;
  caller?: string;
  at: number;
  answered?: number;
  firstAnswered?: number;
  state: "connecting" | "ringing" | "connected";
  pcma: boolean;
  codec: PhoneCodec;
  retune?: boolean;
  heldBy?: string;
  changing?: boolean;
  ringing?: string[];
  ringAt?: number;
  diagnostic?: Diagnostic;
  originIncoming?: boolean;
  tones?: boolean;
  devices: Map<string, { id: string; seen: number }>;
  deadline: number;
  lineName?: string;
  revision?: number;
}
interface Preview extends Destination {
  grants?: ReadonlyMap<string, number>;
  workspace: string;
  user: string;
  device: string;
  expires: number;
  revision: number;
}
export interface SettingsInput extends Omit<Settings, "lines" | "initialized"> {
  lines: (Omit<Line, "secret"> & { password?: string; hasPassword?: boolean })[];
  terminate?: boolean;
  probe?: string;
}
export interface Control {
  target?: string;
  action: "hold" | "resume" | "transfer" | "retune" | "start" | "answer" | "decline" | "end";
  id: string;
  device: string;
  sdp?: string;
}

const participants = (c: Call) => [c.caller, ...(c.ringing ?? [c.recipient])].filter((u): u is string => !!u);
const participant = (c: Call, user: string) => participants(c).includes(user);
interface Diagnostic { at: number; status?: number; detail?: string; mediaError?: boolean }
function diagnostic(e: EngineEvent, at: number): Diagnostic {
  const status = Number.isInteger(e.status) && e.status! >= 200 && e.status! < 700 ? e.status : undefined;
  const detail = e.detail && /^D\d{1,3}$/.test(e.detail) ? e.detail : undefined;
  return { at, status, detail, mediaError: e.mediaError || undefined };
}
const system = (workspace: string): ExecutionContext => ({ workspace, actor: SYSTEM_ACTOR, scopes: [], channel: "page", requestId: randomUUID() });
function interactive(ctx: ExecutionContext) {
  return ctx.channel === "http" && ctx.actor.kind === "person" && !ctx.actor.agent && !ctx.delegation &&
    !ctx.taskId && !ctx.flowStep && !ctx.preview && ctx.role !== "guest";
}
function admin(ctx: ExecutionContext) {
  if (!interactive(ctx) || !administers(ctx.role)) throw denied();
}

export function createPhone(p: Ports) {
  const { repository, now, installation } = p;
  const settings = new Map<string, Settings>();
  const calls = new Map<string, Call>();
  const previews = new Map<string, Preview>();
  const registration = new Map<string, Diagnostic & { ok: boolean }>();
  const failures = new Map<string, Diagnostic>();
  const checks = new Map<string, Diagnostic>();
  const lineOwners = new Map<string, string>();
  const suspended = new Set<string>();
  let saving = false;
  let engine: PhoneEngine | undefined, ready = false, stopping = false;
  let retry: ReturnType<typeof setTimeout> | undefined;
  const get = (ws: string) => settings.get(ws) ?? emptySettings();
  const busy = (ws: string, user: string) => [...calls.values()].find(c => c.workspace === ws && participant(c, user));
  const lineFor = (ws: string, id?: string) => get(ws).lines.find(l => l.id === id);

  function publishedLine(ws: string, id?: string) {
    if (!id) return;
    const line = lineFor(ws, id);
    if (!line || line.paused || lineOwners.get(id) !== ws) throw denied();
    return line;
  }

  async function member(ws: string, user: string) {
    if (p.members?.membership) {
      const entry = await p.members.membership(ws, user);
      return entry?.state === "active" && entry.role !== "guest" && !entry.sample;
    }
    const roles = await p.members?.roles?.(ws, [user]);
    if (roles) return roles.has(user) && roles.get(user) !== "guest";
    return !!(await p.members?.people(ws, [user]))?.length;
  }

  async function directory(ws: string, user: string, base: Settings) {
    const roster = base.enabled ? await p.members?.starterRoster?.(ws, now()) : undefined;
    const temporary = new Map(roster?.map(person => [person.userId, person.since]));
    return { cfg: temporary.has(user) ? { ...base, lines: [] } : base, temporary };
  }

  // Keep one list of numbers. Remember deliberate vacancies even after sign-in changes.
  async function initialize(ws: string, current: Settings, team: { userId: string; position: number }[]) {
    const initialized = new Set(current.initialized);
    const active = new Set(team.map(person => person.userId));
    const removed = new Set<string>();
    let changed = false;
    for (const id of initialized) {
      if (active.has(id)) continue;
      const entry = await p.members?.membership?.(ws, id);
      if (entry?.sample && entry.state !== "departed") continue;
      if (!entry || entry.state === "departed") removed.add(id);
      initialized.delete(id);
      changed = true;
    }
    if (!changed && team.every(person => initialized.has(person.userId))) return current;
    const extensions = current.extensions.filter(entry => !removed.has(entry.user));
    const assigned = new Set(extensions.map(entry => entry.user));
    const taken = new Set(extensions.map(entry => entry.number));
    for (const { userId, position } of team) {
      if (initialized.has(userId)) continue;
      initialized.add(userId);
      const number = starterExtension(position);
      if (assigned.has(userId) || taken.has(number) || extensions.length >= 1000) continue;
      if (current.lines.some(line => line.office && line.prefixes.some(prefix => number.startsWith(prefix)))) continue;
      extensions.push({ user: userId, number });
      taken.add(number);
    }
    return { ...current, extensions, initialized: [...initialized] };
  }

  async function syncExtensions(ws: string) {
    if (!installation || !p.members?.starterRoster || !p.members.membership) return;
    const current = get(ws);
    const next = await initialize(ws, current, await p.members.starterRoster(ws, now()));
    if (next === current) return;
    await persist(system(ws), { ...next, revision: current.revision + 1 }, current, false);
  }

  async function allowed(ws: string, user: string, temporary: Temporary, line?: string) {
    if (temporary.has(user)) return !line && temporary.get(user) !== undefined;
    return member(ws, user);
  }

  function grantsFor(temporary: Temporary, users: string[]) {
    const grants = new Map<string, number>();
    for (const id of users) {
      const since = temporary.get(id);
      if (since !== undefined) grants.set(id, since);
    }
    return grants.size ? grants : undefined;
  }

  function sameGrants(previous: Temporary | undefined, current: Temporary, users: string[]) {
    return users.every(id => previous?.get(id) === current.get(id) && (!current.has(id) || current.get(id) !== undefined));
  }

  // Reserve the phone participants under the same workspace lock that checks phoneBusy on a Meet join.
  async function reserve(ws: string, users: string[], claim: (available: string[]) => void) {
    await repository.atomically(ws, async store => {
      const free: string[] = [];
      for (const user of users) if (!await store.phoneOccupied(ws, user)) free.push(user);
      claim(free.filter(user => !busy(ws, user)));
    });
  }

  async function request<T = unknown>(op: string, args: object) {
    if (!engine || !ready) throw unavailable();
    return engine.request<T>(op, args);
  }

  async function wire(line: Line, group = [line]) {
    const password = line.secret && await p.secrets?.read(line.secret);
    if (line.auth !== "ip" && !password) throw unavailable();
    const routes = group.filter(l => l.recipient).map(({ id, number }) => ({ id, number }));
    return { id: keyOf(line), server: line.server, number: line.number, provider: line.provider, peers: line.peers,
      transport: line.transport, secure: !!line.secure, codec: codecOf(line) === "auto" ? null : codecOf(line), routes,
      register: line.auth === "register" && !!routes.length,
      username: line.auth === "ip" ? "" : line.username, password: password ?? "" };
  }

  async function publish(ws: string, prior?: Settings, allowed?: boolean) {
    const current = get(ws);
    const enabled = allowed ?? (current.enabled && current.lines.length > 0 && await p.enabled(ws));
    const groups = connections(current.enabled && enabled ? current.lines.filter(l => !l.paused) : []);
    const previous = connections(prior?.lines.filter(l => lineOwners.get(l.id) === ws) ?? []);
    if (enabled) suspended.delete(ws);
    else suspended.add(ws);
    for (const line of prior?.lines ?? []) {
      lineOwners.delete(line.id);
      failures.delete(line.id);
    }
    for (const id of previous.keys()) {
      if (groups.has(id)) continue;
      registration.delete(id);
      checks.delete(id);
      if (ready) await request("remove", { call: id });
    }
    if (!ready || !installation) return;
    for (const [id, group] of groups) {
      for (const line of group) validateLine(line, installation);
      const old = previous.get(id);
      if (JSON.stringify(old) !== JSON.stringify(group)) {
        const rebind = !old || !old.some(l => l.recipient) || !group.some(l => l.recipient) ||
            old[0].auth !== group[0].auth || old[0].username !== group[0].username || old[0].secret !== group[0].secret ||
            old[0].server !== group[0].server || old[0].transport !== group[0].transport;
        if (rebind) {
          registration.delete(id);
          checks.delete(id);
        }
        await request("publish", { line: { ...await wire(group[0], group), rebind } });
      }
      for (const line of group) lineOwners.set(line.id, ws);
    }
  }

  function view(c: Call, user: string) {
    const incoming = c.caller !== user;
    return { id: c.id, incoming, number: incoming ? c.from : c.number, line: c.line, lineName: c.lineName, revision: c.revision,
      peer: c.line ? undefined : incoming ? c.caller : c.recipient,
      at: c.at, answered: c.answered, state: c.state, pcma: c.pcma, tones: c.tones, codec: c.codec,
      held: !!c.heldBy, mine: c.heldBy === user, diagnostic: c.diagnostic };
  }

  async function record(c: Call, result: string, ended?: number, users = participants(c), partial = false) {
    // Test accounts may be handed to a different person on the next grant.
    users = users.filter(user => !c.grants?.has(user));
    const finished = ended !== undefined && !partial;
    if (!users.length && !finished) return;
    await repository.atomically(async store => {
      for (const [index, user] of users.entries()) {
        const outcome = result === "missed" && c.caller === user ? "cancelled" : result;
        await store.putPhoneRecord(c.workspace, user, c.id, c.at, JSON.stringify({
          ...view(c, user), ended, result: outcome, secondary: partial || index > 0,
          firstAnswered: c.firstAnswered, originIncoming: c.originIncoming,
        }));
      }
      if (finished) await p.events.publish(system(c.workspace), "rtc.phone.ended", { id: c.id },
        { subject: c.id, liveCandidates: users });
    });
  }

  async function end(c: Call, reason: string, remote = false) {
    if (!calls.delete(c.id)) return;
    if (!remote && ready) await request("end", { call: c.id }).catch(p.failed);
    await record(c, reason, now());
  }

  async function incoming(e: EngineEvent) {
    const ws = lineOwners.get(e.line);
    const line = ws && lineFor(ws, e.line);
    if (!ws || !line || !line.recipient || !get(ws).enabled || line.paused || !await p.enabled(ws) || !await p.mediaAllowed(system(ws), e.call)) {
      await request("end", { call: e.call });
      return;
    }
    const candidates: string[] = [];
    for (const user of recipients(line)) {
      if (!await member(ws, user)) continue;
      candidates.push(user);
    }
    const codec = e.codec ?? codecOf(line);
    const from = /^\+?\d{2,16}$/.test(e.from ?? "") ? e.from! : "";
    const c: Call = { id: e.call, workspace: ws, line: line.id, lineName: line.name,
      revision: get(ws).revision, originIncoming: true, from: line.office ? from : publicNumber(from, regionOf(line)),
      number: line.number, state: "ringing", at: now(), codec, pcma: codec === "pcma", devices: new Map(),
      deadline: now() + line.maxMinutes * 60_000 };
    await reserve(ws, candidates, ringing => {
      if (!ringing.length || lineFor(ws, line.id) !== line || lineOwners.get(line.id) !== ws ||
          [...calls.values()].filter(call => call.line === line.id).length >= line.concurrency) return;
      c.ringing = ringing;
      c.recipient = ringing[0];
      calls.set(c.id, c);
    });
    if (calls.get(c.id) !== c) {
      await request("end", { call: c.id });
      if (candidates.length && lineFor(ws, line.id) === line) await record(c, "busy", now(), candidates);
      return;
    }
    try {
      await request("ring", { call: c.id });
      if (calls.has(c.id)) await record(c, "interrupted");
    } catch { await end(c, "failed"); }
  }

  async function notice(e: EngineEvent) {
    if (e.event === "offline") {
      ready = false;
      registration.clear();
      lineOwners.clear();
      if (!stopping) retry = setTimeout(() => void start(), 5000).unref();
      await Promise.all([...calls.values()].map(c => end(c, "interrupted", true)));
    } else if (e.event === "incoming") {
      await incoming(e);
    } else if (e.event === "registration") {
      if (lineOwners.has(e.line) || [...settings.values()].some(cfg => cfg.lines.some(l => keyOf(l) === e.line))) {
        registration.set(e.line, { ...diagnostic(e, now()), ok: !!e.ok });
      }
    } else if (e.event === "rejected") {
      if (lineOwners.has(e.line)) failures.set(e.line, diagnostic(e, now()));
    } else {
      const c = calls.get(e.call);
      if (!c) return;
      if (e.event === "retune" && e.codec && c.line && c.caller) {
        c.codec = e.codec;
        c.retune = true;
        c.state = "connecting";
      } else if (e.event === "connected") {
        if (e.codec) c.codec = e.codec;
        if (c.line) failures.delete(c.line);
        if (c.answered !== undefined) return;
        c.state = "connected";
        c.answered = now();
        c.firstAnswered ??= c.answered;
        c.tones = e.tones;
        await record(c, "interrupted");
      } else {
        if (e.event === "failed") {
          c.diagnostic = diagnostic(e, now());
          if (c.line) failures.set(c.line, c.diagnostic);
        }
        await end(c, e.event === "failed" ? "failed" : c.answered ? "ended" : "missed", true);
      }
    }
  }

  async function start() {
    if (!installation || stopping) return;
    try {
      const { bind, publicIp, sources, media, ports } = installation;
      engine = p.launch(installation, e => { void notice(e).catch(p.failed); });
      const tls = bind && { bind: installation.tlsBind, cert: installation.tlsCert, key: installation.tlsKey,
        roots: installation.tlsCa ? await readFile(installation.tlsCa, "utf8") : rootCertificates.join("\n") };
      const hello = await engine.request<{ version: number }>("init", { version: 2, bind, publicIp, sources, media, ports, tls });
      if (hello.version !== 2) throw unavailable();
      ready = true;
      for (const ws of settings.keys()) await publish(ws).catch(p.failed);
    } catch { p.failed(); engine?.close(); }
  }

  async function status(ctx: ExecutionContext, device?: string) {
    const ws = ctx.workspace, user = ctx.actor.id;
    const base = get(ws);
    if (!installation || !base.enabled || ctx.actor.kind !== "person" || ctx.role === "guest" || !await p.enabled(ws)) return { enabled: false };
    const { cfg, temporary } = await directory(ws, user, base);
    const mine = cfg.extensions.find(x => x.user === user);
    if (!mine || !await allowed(ws, user, temporary)) return { enabled: false };
    const active = busy(ws, user);
    const c = active && sameGrants(active.grants, temporary, participants(active)) ? active : undefined;
    const owned = c?.devices.get(user);
    const browser = interactive(ctx);
    if (browser && owned && owned.id === device) owned.seen = now();
    const lines = cfg.lines.filter(l => lineOwners.get(l.id) === ws && !l.paused && l.callers.includes(user)).map(l => ({ id: l.id, name: l.name, number: l.number, office: l.office, prefixes: l.prefixes, region: regionOf(l) }));
    const extensions = cfg.extensions.map(({ number, user }) => temporary.has(user)
      ? { number, user, internalOnly: true, inactive: temporary.get(user) === undefined }
      : { number, user });
    return { enabled: true, ready, number: mine.number, lines, extensions, revision: cfg.revision,
      call: c && { ...view(c, user), retune: !!c.retune && owned?.id === device,
        ice: browser && (c.caller !== user && c.state === "ringing" || c.retune && owned?.id === device) ? await p.ice(c.id) : undefined, other: owned && owned.id !== device } };
  }

  async function read(ctx: ExecutionContext) {
    admin(ctx);
    const current = get(ctx.workspace);
    const team = installation ? await p.members?.starterRoster?.(ctx.workspace, now()) ?? [] : [];
    // The phone service may have been installed after the team. Preview initial numbers until the first save.
    const cfg = current.revision ? current : await initialize(ctx.workspace, current, team);
    const usage = cfg.lines.length ? await repository.phoneUsage(ctx.workspace, now() - Math.min(cfg.retention, 30) * 86400_000) : [];
    const pending = team.filter(person => person.since === undefined).map(person => person.userId);
    return { enabled: cfg.enabled, revision: cfg.revision, retention: cfg.retention, pending,
      extensions: cfg.extensions.map(({ user, number }) => ({ user, number })),
      usage, installed: !!installation, ready, sip: !!installation?.bind, sources: installation?.sources ?? [],
      address: installation?.publicIp ?? "", bind: installation?.bind ?? "",
      tlsBind: installation?.tlsBind ?? "", self: ctx.actor.id,
      lines: cfg.lines.map(({ secret, ...line }) => {
        const id = keyOf(line), reg = registration.get(id);
        return { ...line, connection: id, codec: codecOf(line), region: regionOf(line), hasPassword: !!secret, registered: reg?.ok,
          health: { registration: reg, failure: failures.get(line.id), probe: checks.get(id) } };
      }) };
  }

  async function configure(ctx: ExecutionContext, input: SettingsInput, check: boolean) {
    admin(ctx);
    if (input.probe) {
      const line = lineFor(ctx.workspace, input.probe);
      if (!check || !installation || !line || line.paused || !get(ctx.workspace).enabled || get(ctx.workspace).revision !== input.revision) throw conflict();
      validateLine(line, installation);
      const result = await request<{ status?: number }>("probe", { server: line.server, transport: line.transport });
      if (lineFor(ctx.workspace, line.id) !== line) throw conflict();
      checks.set(keyOf(line), { at: now(), status: result.status ?? undefined });
      return read(ctx);
    }
    if (saving) throw conflict();
    saving = true;
    try { return await save(ctx, input, check); }
    finally { saving = false; }
  }

  async function save(ctx: ExecutionContext, input: SettingsInput, check: boolean) {
    const ws = ctx.workspace, current = get(ws);
    if (input.revision !== current.revision) throw conflict();
    // A disconnected service or stale directory entry must never block an emergency stop.
    if (input.terminate && !input.enabled && !check) {
      const next = { ...current, enabled: false, revision: current.revision + 1 };
      await commit(ctx, next, current, true);
      return read(ctx);
    }
    if (!installation || !ready) throw unavailable();
    const ids = new Set(input.extensions.map(x => x.user));
    const numbers = new Set(input.extensions.map(x => x.number));
    if (ids.size !== input.extensions.length || numbers.size !== ids.size || [...numbers].some(n => !/^[1-9]\d{3,7}$/.test(n) || /^(?:911|999|112|110|119|120)/.test(n))) {
      throw invalid("Use unique, non-reserved extensions with four to eight digits.");
    }
    const roster = await p.members?.roles?.(ws, [...ids]);
    if ([...ids].some(id => !roster?.has(id) || roster.get(id) === "guest")) throw denied();
    const temporary = new Set((await p.members?.starterRoster?.(ws, now()))?.map(person => person.userId));
    for (const id of ids) {
      if (id.startsWith("sample-") && !temporary.has(id) && !await member(ws, id)) throw denied();
    }
    const lines: Line[] = [];
    const passwords = new Map<string, string>();
    for (const line of input.lines) {
      if (line.connection && line.password && line.auth !== "ip") passwords.set(line.connection, line.password);
    }
    for (const raw of input.lines) {
      const prior = current.lines.find(line => line.id === raw.id);
      if (raw.id && !prior) throw conflict();
      const { password, hasPassword: _flag, ...values } = raw;
      const id = prior?.id ?? randomUUID();
      const connection = values.connection || (prior && keyOf(prior)) || id;
      const source = current.lines.find(l => keyOf(l) === connection);
      const replacement = passwords.get(connection) ?? password;
      if (prior && keyOf(prior) !== connection || !source && connection !== id) throw conflict();
      const line: Line = { ...values, id, connection, server: values.server.toLowerCase(),
        secret: values.auth === "ip" ? undefined : replacement ? "pending" : source?.secret };
      if (!line.office) line.number = publicNumber(line.number, regionOf(line));
      if (source && line.secret && !replacement && (line.server !== source.server || line.username !== source.username ||
          line.transport !== source.transport || line.provider !== source.provider)) throw invalid("Enter the password again for this connection.");
      if (password && line.auth !== "ip") {
        if (passwords.has(connection) && passwords.get(connection) !== password) throw conflict();
        passwords.set(connection, password);
      }
      if (!line.name.trim() || lines.some(l => l.id === line.id || l.number === line.number)) throw conflict();
      if ([...recipients(line), ...line.callers].some(id => !ids.has(id) || temporary.has(id))) throw denied();
      validateLine(line, installation);
      if (line.office && [...numbers].some(n => line.prefixes.some(prefix => n.startsWith(prefix)))) throw conflict();
      if (line.recipient && [...settings.entries()].some(([other, state]) => other !== ws && state.lines.some(l => l.recipient && l.number === line.number))) throw conflict();
      if (line.office && lines.some(other => other.office && other.prefixes.some(a =>
        line.prefixes.some(b => a.startsWith(b) || b.startsWith(a))))) throw conflict();
      if (input.enabled && !line.paused && (check || !prior || prior.paused || prior.server !== line.server)) await (p.resolve ?? lookup)(line.server.split(":")[0]).catch(() => { throw invalid("The SIP server could not be resolved."); });
      lines.push(line);
    }
    const groups = connections(lines);
    const registrations = new Set<string>();
    for (const group of groups.values()) {
      const first = group[0];
      if (group.some(l => JSON.stringify(account(l)) !== JSON.stringify(account(first)))) throw invalid("Use the same settings for all numbers on a connection.");
      if (first.auth !== "register" || !group.some(l => l.recipient)) continue;
      const address = first.username + "@" + first.server;
      if (registrations.has(address) || [...settings].some(([other, cfg]) => other !== ws && cfg.lines.some(l =>
        l.auth === "register" && l.recipient && l.username === first.username && l.server === first.server))) throw conflict();
      registrations.add(address);
    }
    if (check) return { checked: true };
    for (const [key, password] of passwords) {
      if (!p.secrets) throw unavailable();
      const secret = await p.secrets.write(password);
      for (const line of groups.get(key)!) line.secret = secret;
    }
    const next: Settings = { enabled: input.enabled, revision: current.revision + 1, extensions: input.extensions,
      initialized: [...new Set([...(current.initialized ?? []), ...temporary])], retention: input.retention, lines };
    await commit(ctx, next, current, !!input.terminate);
    return read(ctx);
  }

  async function persist(ctx: ExecutionContext, next: Settings, current: Settings, terminate: boolean) {
    const ws = ctx.workspace;
    const ids = new Set(next.extensions.map(e => e.user));
    await repository.atomically(async store => {
      if (!await store.setPhoneSettings(ws, current.revision, encodeSettings(next))) throw conflict();
      await p.events.publish(ctx, "rtc.phone.configured", { revision: next.revision });
    });
    settings.set(ws, next);
    for (const c of calls.values()) {
      if (c.workspace === ws && (terminate || !next.enabled || participants(c).some(u => !ids.has(u)))) await end(c, "ended");
    }
  }

  async function commit(ctx: ExecutionContext, next: Settings, current: Settings, terminate: boolean) {
    await persist(ctx, next, current, terminate);
    await publish(ctx.workspace, current).catch(() => {
      // The revision is committed. Restart the engine to discard partially applied routes.
      ready = false;
      engine?.close();
      p.failed();
    });
    for (const old of current.lines) {
      if (old.secret && !next.lines.some(l => l.secret === old.secret)) await p.secrets?.write("", old.secret);
    }
  }

  async function prepare(ctx: ExecutionContext, number: string, device: string, line?: string) {
    if (ctx.actor.kind !== "person" || ctx.role === "guest") throw denied();
    const { cfg, temporary } = await directory(ctx.workspace, ctx.actor.id, get(ctx.workspace));
    if (!await allowed(ctx.workspace, ctx.actor.id, temporary, line)) throw denied();
    if (!ready || !await p.enabled(ctx.workspace)) throw unavailable();
    const dst = resolveNumber(cfg, ctx.actor.id, number, line);
    if (dst.recipient && !await allowed(ctx.workspace, dst.recipient, temporary)) throw denied();
    const grants = grantsFor(temporary, dst.recipient ? [ctx.actor.id, dst.recipient] : [ctx.actor.id]);
    const route = publishedLine(ctx.workspace, dst.line);
    const id = randomUUID();
    const browser = interactive(ctx);
    if (browser) previews.set(id, { ...dst, grants, workspace: ctx.workspace, user: ctx.actor.id, device, expires: now() + 60_000, revision: cfg.revision });
    return { id, ...dst, codec: codecOf(route), pcma: !!route?.pcma, ice: browser ? await p.ice(id) : [] };
  }

  async function changeCall(c: Call, user: string, input: Control) {
    const { action, device, target } = input;
    const ws = c.workspace, base = get(ws);
    const { cfg, temporary } = await directory(ws, user, base);
    if (!sameGrants(c.grants, temporary, participants(c))) throw denied();
    if (c.state !== "connected" || c.changing || c.devices.get(user)?.id !== device || c.heldBy && c.heldBy !== user) throw denied();
    c.changing = true;
    try {
      if (!await p.enabled(ws) || !await allowed(ws, user, temporary) || calls.get(c.id) !== c) throw denied();
      if (action === "hold" || action === "resume") {
        if (!!c.heldBy === (action === "hold")) throw conflict();
        await request(action, { call: c.id });
        c.heldBy = action === "hold" ? user : undefined;
        return { held: !!c.heldBy };
      }
      const destination = cfg.extensions.find(e => e.user === target);
      if (!target || !destination || participant(c, target) || !await allowed(ws, target, temporary, c.line)) throw denied();
      const keepFirst = c.caller !== user;
      const previous = { ...c };
      await reserve(ws, [target], available => {
        if (!available.length || get(ws) !== base || calls.get(c.id) !== c) throw conflict();
        c.state = "connecting";
        c.caller = c.line ? undefined : keepFirst ? previous.caller : previous.recipient;
        c.recipient = target;
        c.grants = grantsFor(temporary, participants(c));
      });
      if (calls.get(c.id) !== c) throw conflict();
      c.devices.delete(user);
      c.heldBy = undefined;
      c.tones = false;
      c.answered = undefined;
      c.ringAt = now();
      if (!keepFirst) c.from = previous.number;
      if (!c.line) c.number = destination.number;
      try {
        await request("transfer", { call: c.id, keepFirst });
        await record(previous, "transferred", now(), [user], true);
        if (calls.has(c.id)) {
          c.state = "ringing";
          await record(c, "interrupted");
        }
      } catch (error) {
        await end(c, "failed");
        throw error;
      }
      return { transferred: true };
    } finally { c.changing = false; }
  }

  async function control(ctx: ExecutionContext, input: Control) {
    if (!interactive(ctx)) throw denied();
    const ws = ctx.workspace, user = ctx.actor.id, { device, action, id } = input;
    if (!ready) throw unavailable();
    const active = calls.get(id);
    if (action !== "start" && (!active || active.workspace !== ws || !participant(active, user))) throw denied();
    if (active && (action === "hold" || action === "resume" || action === "transfer")) return changeCall(active, user, input);
    if (action === "end" || action === "decline") {
      if (!active || (action === "end" ? active.devices.get(user)?.id !== device : active.caller === user || active.state !== "ringing")) throw denied();
      if (action === "decline" && active.ringing && active.ringing.length > 1) {
        active.ringing = active.ringing.filter(u => u !== user);
        active.recipient = active.ringing[0];
        await record(active, "declined", now(), [user], true);
        return { ended: true };
      }
      await end(active, action === "decline" ? "declined" : active.answered ? "ended" : "missed");
      return { ended: true };
    }
    const base = get(ws);
    const { cfg, temporary } = await directory(ws, user, base);
    if (active && !sameGrants(active.grants, temporary, participants(active))) throw denied();
    if (!input.sdp || !await p.enabled(ws) || !await allowed(ws, user, temporary) || !await p.mediaAllowed(ctx, id)) throw denied();
    let c: Call, line: Line | undefined;
    if (action === "start") {
      const preview = previews.get(id);
      if (!preview || preview.user !== user || preview.workspace !== ws || preview.device !== device || preview.expires <= now()) throw conflict();
      previews.delete(id);
      if (cfg.revision !== preview.revision) throw conflict();
      const dst = resolveNumber(cfg, user, preview.number, preview.line);
      if (preview.recipient !== dst.recipient || !sameGrants(preview.grants, temporary, dst.recipient ? [user, dst.recipient] : [user])) throw conflict();
      if (dst.recipient && !await allowed(ws, dst.recipient, temporary)) throw conflict();
      line = publishedLine(ws, dst.line);
      c = { ...dst, grants: preview.grants, id, workspace: ws, caller: user, originIncoming: false, codec: codecOf(line), state: "connecting", at: now(), devices: new Map(), pcma: !!line?.pcma,
        lineName: line?.name, revision: cfg.revision, deadline: now() + (line?.maxMinutes ?? 240) * 60_000 };
      await reserve(ws, participants(c), available => {
        if (get(ws) !== base || !available.includes(user)) throw conflict();
        if (line && [...calls.values()].filter(x => x.line === line!.id).length >= line.concurrency) throw denied();
        if (!dst.recipient || available.includes(dst.recipient)) calls.set(id, c);
      });
      if (calls.get(id) !== c) {
        await record(c, "busy", now());
        throw conflict();
      }
    } else {
      if (await repository.phoneOccupied(ws, user)) throw conflict();
      if (!active || calls.get(id) !== active || !participant(active, user)) throw conflict();
      c = active;
      if (action === "retune") {
        if (!c.retune || c.devices.get(user)?.id !== device) throw denied();
        c.retune = false;
      } else {
        if (c.caller === user || c.state !== "ringing") throw conflict();
        const others = c.ringing?.filter(u => u !== user);
        c.state = "connecting";
        c.ringing = undefined;
        c.recipient = user;
        if (others?.length) await record(c, "elsewhere", now(), others, true);
      }
    }
    c.devices.set(user, { id: device, seen: now() });
    try {
      await record(c, "interrupted");
      const account = line && await wire(line);
      if (!calls.has(id) || line && line !== publishedLine(ws, line.id)) throw conflict();
      const answer = await request<{ sdp: string }>(action, { call: id, sdp: input.sdp, codec: c.codec, pcma: c.pcma, line: account, number: c.number });
      if (action === "start" && !c.answered) c.state = "ringing";
      return { id, sdp: answer.sdp };
    } catch (error) {
      await end(c, "failed");
      throw error;
    }
  }

  let cleanup = 0;
  async function sweep() {
    for (const [id, preview] of previews) if (preview.expires <= now()) previews.delete(id);
    for (const [ws, cfg] of settings) {
      if (!ready || saving || !cfg.enabled || !cfg.lines.length) continue;
      const enabled = await p.enabled(ws);
      if (saving || get(ws) !== cfg || enabled !== suspended.has(ws)) continue;
      saving = true;
      try { await publish(ws, cfg, enabled); }
      finally { saving = false; }
    }
    for (const c of calls.values()) {
      if (c.deadline <= now() || !c.answered && now() - (c.ringAt ?? c.at) > 45_000) await end(c, c.answered ? "ended" : "missed");
      else if ([...c.devices.values()].some(d => now() - d.seen > 30_000) || !await p.enabled(c.workspace) ||
          !await p.mediaAllowed(system(c.workspace))) await end(c, "interrupted");
      else {
        const users = participants(c);
        if (c.grants) {
          const { temporary } = await directory(c.workspace, c.caller!, get(c.workspace));
          if (!sameGrants(c.grants, temporary, users)) { await end(c, "ended"); continue; }
        }
        for (const user of users) if (!c.grants?.has(user) && !await member(c.workspace, user)) await end(c, "ended");
      }
    }
    if (cleanup < now()) {
      cleanup = now() + 3_600_000;
      for (const [ws, cfg] of settings) await repository.expirePhoneRecords(ws, now() - cfg.retention * 86400_000);
    }
  }
  return {
    status, read, configure, prepare, control, busy, syncExtensions,
    async history(ctx: ExecutionContext, before = now() + 1) {
      if (ctx.actor.id.startsWith("sample-") && (await p.members?.membership?.(ctx.workspace, ctx.actor.id))?.sample) return { entries: [] };
      const rows = await repository.phoneRecords(ctx.workspace, ctx.actor.id, before, 30);
      const cutoff = now() - get(ctx.workspace).retention * 86400_000;
      return { entries: rows.map(row => JSON.parse(row)).filter(v => v.at >= cutoff && (!calls.has(v.id) || !participant(calls.get(v.id)!, ctx.actor.id))) };
    },
    async open() {
      for (const row of await repository.phoneSettings()) settings.set(row.workspace_id, decodeSettings(row.settings));
      for (const ws of settings.keys()) await syncExtensions(ws);
      await start();
    },
    sweep,
    async close() {
      stopping = true;
      clearTimeout(retry);
      await Promise.all([...calls.values()].map(c => end(c, "interrupted")));
      engine?.close();
    },
  };
}
export type PhoneService = ReturnType<typeof createPhone>;
