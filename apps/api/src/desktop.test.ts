import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { test, type TestContext } from "node:test";
import { routes } from "@open-workspace/core/api";
import { DESKTOP_ACCESS, DESKTOP_CODE_LIFE, desktopRoutes, type DesktopInfo } from "@open-workspace/core/desktop";
import { LIVE_PROTOCOL } from "@open-workspace/core/live";
import type { MemberSession } from "@open-workspace/core/session-control";
import { accountsServerOn, PAGE, type Headers } from "./testing.ts";

/*
 * The desktop client's way in (DT1, decision 0138), over HTTP on SQLite and on PostgreSQL. The scenarios are in
 * apps/desktop/DESIGN.md.
 *
 * DAT-01: a computer connected from the desktop's own request acts as the person, where an app acting for them may not.
 * DAT-02: a code works once, in time, and only with the secret it was bound to; everything else gets one refusal.
 * DAT-03: a hand-over keeps the sign-in's age, end and way; an administrator's sign-out and the setting end it.
 * DAT-04: the server's half: the link names the address the person is on, and a place inside the page alone.
 */

type Engine = "sqlite" | "postgres";
const HOUR = 3_600_000;
const hash = (value: string) => createHash("sha256").update(value).digest("hex");
const AGENT = "OpenWorkspaceDesktop/0.1.0";
const client = { version: "0.1.0", system: "macos" };

async function on(context: TestContext, engine: Engine, variables: Record<string, string> = {}) {
  const server = await accountsServerOn(context, engine, variables);
  const { call, database } = server;
  const secret = () => {
    const verifier = randomBytes(32).toString("base64url");
    return { verifier, desktop: { port: 49152, state: randomBytes(16).toString("base64url"), challenge: createHash("sha256").update(verifier).digest("base64url") } };
  };
  const make = (who: Headers, account: string, more: object = {}, workspace = "default") =>
    call("POST", desktopRoutes.code, { account, workspace, approve: true, ...more }, who);
  const codeOf = (answer: { body: { address: string } }) => new URL(answer.body.address).searchParams.get("code")!;
  const exchange = (body: object, headers: Headers = {}) => call("POST", desktopRoutes.session, { client, ...body }, { "user-agent": AGENT, ...headers });
  const cookieOf = (answer: { headers: Record<string, unknown> }): Headers =>
    ({ cookie: String([answer.headers["set-cookie"]].flat()[0]).split(";")[0], "user-agent": AGENT });
  /** Connects a computer of `account` from the desktop's own request, and answers what the desktop then sends. */
  async function connect(who: Headers, account: string) {
    const { verifier, desktop } = secret();
    const made = await make(who, account, { desktop });
    assert.equal(made.status, 200, JSON.stringify(made.body));
    const exchanged = await exchange({ code: codeOf(made), verifier });
    assert.equal(exchanged.status, 200, JSON.stringify(exchanged.body));
    return { headers: cookieOf(exchanged), body: exchanged.body };
  }
  const who = async (headers: Headers) => (await call("GET", routes.session, undefined, headers)).body.principal?.user.id as string | undefined;
  /** A session of `user` that began `hoursAgo` and ends in `hoursLeft`, signed in with `method`. */
  async function session(user: string, hoursAgo: number, hoursLeft: number, method?: "password" | "code"): Promise<Headers & { id: string }> {
    const token = randomBytes(16).toString("hex");
    const now = Date.now();
    await database.accounts.putSession(hash(token), user, now - hoursAgo * HOUR, now + hoursLeft * HOUR, undefined, method);
    return { cookie: `ow_session=${token}`, origin: PAGE, id: hash(token) };
  }
  return { ...server, secret, make, codeOf, exchange, connect, who, session };
}

for (const engine of ["sqlite", "postgres"] as const) {
  const where = engine === "sqlite" ? "SQLite" : "PostgreSQL";

  test(`DAT-01 on ${where}: a connected computer is the person, and not an app that acts for them`, async (context) => {
    const { call, capability, person, app, connect, make, who, database } = await on(context, engine);
    const ada = await person("ada", "member");
    const hedy = await person("hedy", "admin");

    const info = await call("GET", desktopRoutes.info);
    assert.equal(info.status, 200);
    const found = info.body as DesktopInfo;
    assert.equal(found.product, "open-workspace");
    assert.equal(found.desktop, 1);
    assert.equal(found.signIn, true);
    assert.ok(found.protocols.includes(LIVE_PROTOCOL));
    assert.deepEqual(Object.keys(found).sort(), ["desktop", "product", "protocols", "signIn", "version"], "an address tells a stranger nothing of its organizations");

    const { headers, body } = await connect(ada, "ada");
    assert.equal(body.user.id, "ada");
    assert.equal(body.workspace.id, "default");
    assert.equal(body.token, undefined, "the token is in the cookie alone");
    const session = (await call("GET", routes.session, undefined, headers)).body;
    assert.equal(session.principal.user.id, "ada");
    assert.equal(session.principal.kind, "person");
    assert.equal(session.principal.via, undefined);

    // Triaging a security alert is an administrator's act in person: an app acting for them is refused, their desktop is not.
    const now = Date.now();
    await database.securityAlerts.upsert({
      id: "alert", workspace: "default", kind: "brute_force_signin", severity: "low", status: "open", title: "Alert", summary: "Something to look at.",
      dedupeKey: "alert", eventCount: 1, firstSeenAt: now, lastSeenAt: now, updatedAt: now, auditFilter: {},
    });
    const helper = await app("Helper", hedy, "read write administer");
    const office = (await connect(hedy, "hedy")).headers;
    const asApp = await capability("admin.alert.update", { id: "alert", status: "resolved" }, helper.headers);
    assert.equal(asApp.body.code, "forbidden", JSON.stringify(asApp.body));
    const asDesktop = await capability("admin.alert.update", { id: "alert", status: "resolved" }, office);
    assert.equal(asDesktop.status, 200, JSON.stringify(asDesktop.body));

    // An app cannot connect a computer, a stranger cannot, and no other page can.
    assert.equal((await make({ ...helper.headers, origin: PAGE }, "hedy")).status, 403);
    assert.equal((await make({ origin: PAGE }, "ada")).status, 403);
    assert.equal((await make({ ...ada, origin: "https://elsewhere.example" }, "ada")).status, 403);
    assert.equal((await make({ cookie: ada.cookie }, "ada")).status, 403);
    // An answer for another account or organization than the session's connects nothing.
    assert.equal((await make(ada, "hedy")).body.reason, "session");
    assert.equal((await make(ada, "ada", {}, "elsewhere")).body.reason, "session");

    // An administrator sees the computer for what it is, and the connection in the audit.
    const listed = (await capability("identity.session.list", { user: "ada" }, hedy)).body as { sessions: MemberSession[] } | MemberSession[];
    const sessions = Array.isArray(listed) ? listed : listed.sessions;
    assert.ok(sessions.some((entry) => entry.device === "Open Workspace on macOS"), JSON.stringify(sessions));
    const audited = JSON.stringify((await capability("admin.audit.list", { capability: "identity.desktop.connect" }, hedy)).body);
    assert.match(audited, /identity\.desktop\.connect/);
    const told = (await capability("workspace.event.list", { types: ["identity.desktop.connected"], limit: 10 }, hedy)).body.events as { data: object }[];
    assert.ok(told.some((event) => JSON.stringify(event.data).includes('"macos"')), JSON.stringify(told));
    // Signing out on the desktop ends its session and leaves the page's.
    assert.equal((await call("POST", routes.signOut, undefined, headers)).status, 204);
    assert.equal(await who(headers), undefined);
    assert.equal(await who(ada), "ada");
    assert.equal((await database.accounts.sessionsOf("ada", Date.now())).length, 1);
  });

  test(`DAT-02 on ${where}: a code works once, in time, and only with its own secret`, async (context) => {
    const { person, secret, make, codeOf, exchange, database } = await on(context, engine);
    const ada = await person("ada", "member");
    const before = async () => (await database.accounts.sessionsOf("ada", Date.now())).length;
    const refused = async (body: object) => {
      const answer = await exchange(body);
      assert.deepEqual([answer.status, answer.body.reason, answer.headers["set-cookie"]], [400, "code", undefined], JSON.stringify(answer.body));
      return answer.body.message as string;
    };
    const messages = new Set<string>();

    const first = secret();
    const code = codeOf(await make(ada, "ada", { desktop: first.desktop }));
    // Without the secret, with another one, and then with the right one: a wrong try spends the code.
    messages.add(await refused({ code }));
    messages.add(await refused({ code, verifier: first.verifier }));
    messages.add(await refused({ code: codeOf(await make(ada, "ada", { desktop: first.desktop })), verifier: secret().verifier }));
    // A code of the page's own link is bound to no secret, and does not pass for one that is.
    messages.add(await refused({ code: codeOf(await make(ada, "ada")), verifier: secret().verifier }));
    messages.add(await refused({ code: randomBytes(32).toString("base64url") }));
    // Late by a second.
    const late = randomBytes(32).toString("base64url");
    await database.accounts.putAttempt({ state: hash(late), method: "desktop", memo: JSON.stringify({ session: hash(ada.cookie.split("=")[1]), user: "ada", workspace: "default" }), returnTo: "", createdAt: Date.now() - DESKTOP_CODE_LIFE - 1000 });
    messages.add(await refused({ code: late }));
    // Another kind of attempt kept in the same place is no code.
    const other = randomBytes(32).toString("base64url");
    await database.accounts.putAttempt({ state: hash(other), method: "oidc", memo: "{}", returnTo: "", createdAt: Date.now() });
    messages.add(await refused({ code: other }));
    assert.equal(messages.size, 1, "every refusal of a code says the same");
    assert.equal(await before(), 1, "no refusal started a session");

    // Two at once with one code: one session.
    const second = secret();
    const once = codeOf(await make(ada, "ada", { desktop: second.desktop }));
    const both = await Promise.all([exchange({ code: once, verifier: second.verifier }), exchange({ code: once, verifier: second.verifier })]);
    assert.deepEqual(both.map((answer) => answer.status).sort(), [200, 400]);
    assert.equal(await before(), 2);

    // A script in a browser cannot exchange one, and the code it tried stays good for the desktop.
    const kept = codeOf(await make(ada, "ada"));
    assert.equal((await exchange({ code: kept }, { origin: PAGE })).status, 403);
    assert.equal((await exchange({ code: kept }, { "sec-fetch-site": "same-origin" })).status, 403);
    assert.equal((await exchange({ code: kept })).status, 200);

    // The answer goes to this computer alone, and a page cannot name another place for it.
    for (const port of [80, 1023, 65536]) assert.equal((await make(ada, "ada", { desktop: { ...first.desktop, port } })).status, 400);
    const answer = new URL((await make(ada, "ada", { desktop: first.desktop, address: "https://elsewhere.example" })).body.address);
    assert.equal(answer.origin + answer.pathname, "http://127.0.0.1:49152/connected");
    assert.equal(answer.searchParams.get("state"), first.desktop.state);
    const declined = new URL((await make(ada, "ada", { approve: false, desktop: first.desktop })).body.address);
    assert.deepEqual([declined.searchParams.get("error"), declined.searchParams.get("code")], ["declined", null]);
  });

  test(`DAT-03 on ${where}: a hand-over keeps the sign-in it came from, and ends with it`, async (context) => {
    const { call, capability, person, organization, database, session, connect, make, codeOf, exchange, secret, who } = await on(context, engine);
    await person("ada", "member");
    const hedy = await person("hedy", "admin");
    const old = await session("ada", 100, 3, "password");
    const { headers, body } = await connect(old, "ada");
    const [made] = (await database.accounts.sessionsOf("ada", Date.now())).filter((entry) => entry.userAgent?.startsWith("OpenWorkspaceDesktop/"));
    const parent = (await database.accounts.sessionsOf("ada", Date.now())).find((entry) => entry.id === old.id)!;
    assert.deepEqual([made.createdAt, made.expiresAt, made.method], [parent.createdAt, parent.expiresAt, "password"]);
    assert.equal(body.endsAt, parent.expiresAt);
    // A chain of hand-overs from the desktop's own session gets no further.
    const again = await connect({ ...headers, origin: PAGE }, "ada");
    assert.equal(again.body.endsAt, parent.expiresAt);

    // The sign-in it was made from ended before the code was exchanged.
    const brief = await session("ada", 1, 3);
    const pending = secret();
    const code = codeOf(await make(brief, "ada", { desktop: pending.desktop }));
    await database.accounts.removeSession(brief.id);
    assert.equal((await exchange({ code, verifier: pending.verifier })).body.reason, "code");

    // Someone who left the organization in between is not let in.
    await organization("elsewhere", "Elsewhere Inc.");
    await database.organization.putMember("elsewhere", "ada", "member", "active", "test", Date.now());
    const away = await session("ada", 1, 3);
    await database.accounts.setSessionWorkspace(away.id, "elsewhere");
    const left = codeOf(await make(away, "ada", {}, "elsewhere"));
    await database.organization.putMember("elsewhere", "ada", "member", "suspended", "test", Date.now());
    assert.equal((await exchange({ code: left })).body.reason, "code");
    await database.organization.putMember("elsewhere", "ada", "member", "active", "test", Date.now());

    // Written before the setting changes: this second connection waits a quarter second for the server's own writes.
    const there = await session("ada", 1, 3);
    await database.accounts.setSessionWorkspace(there.id, "elsewhere");

    // The organization turns the desktop off: the connected computer is nobody at its next call, the page stays.
    const waiting = codeOf(await make(old, "ada"));
    const set = async (value: boolean, expectedVersion: number) => {
      const changed = await capability("admin.setting.change", { key: DESKTOP_ACCESS, value, expectedVersion }, hedy);
      assert.equal(changed.status, 200, JSON.stringify(changed.body));
      return changed;
    };
    assert.equal(await who(headers), "ada");
    await set(false, 0);
    assert.equal(await who(headers), undefined);
    assert.equal((await capability("drive.file.list", {}, headers)).status, 401);
    assert.equal(await who(old), "ada");
    // Refused means that nothing was started, and that the administrator can read of it.
    const sessions = async () => (await database.accounts.sessionsOf("ada", Date.now())).map((entry) => entry.id).sort();
    const before = await sessions();
    assert.equal((await make(old, "ada")).body.reason, "off");
    assert.equal((await exchange({ code: waiting })).body.reason, "off");
    const refused = (await capability("admin.audit.list", { capability: "identity.desktop.connect", outcome: "forbidden" }, hedy)).body;
    const started = (await sessions()).filter((id) => !before.includes(id));
    assert.deepEqual([started, JSON.stringify(refused).match(/"decision":"policy"/g)?.length], [[], 2]);
    // One that works in another organization cannot come over, and works on there.
    const other = codeOf(await make(there, "ada", {}, "elsewhere"));
    const connected = await exchange({ code: other });
    assert.equal(connected.status, 200, JSON.stringify(connected.body));
    const abroad = { cookie: String([connected.headers["set-cookie"]].flat()[0]).split(";")[0], "user-agent": AGENT };
    assert.equal((await call("PUT", routes.sessionWorkspace, { workspace: "default" }, abroad)).status, 403);
    assert.equal(await who(abroad), "ada");
    await set(true, 1);
    assert.equal(await who(headers), "ada", "turning it on again gives the computer back");

    // An administrator signs the person out: the desktop's session began with the sign-in, so it ends with it.
    assert.equal((await capability("identity.session.end", { user: "ada", all: true }, hedy)).status, 200);
    assert.equal(await who(headers), undefined);
  });

  test(`DAT-04 on ${where}: the page's link names the address the person is on, and a place inside the page`, async (context) => {
    const { person, make, codeOf, exchange } = await on(context, engine, { WORKSPACE_URL: "http://192.168.20.7:4999" });
    const ada = await person("ada", "member");
    const link = async (open?: string) => new URL((await make(ada, "ada", open === undefined ? {} : { open })).body.address);
    const placed = await link("#/file/abc123?view=1");
    assert.equal(`${placed.protocol}//${placed.host}`, "open-workspace://connect");
    assert.equal(placed.searchParams.get("server"), "http://192.168.20.7:4999");
    assert.equal(placed.searchParams.get("open"), "#/file/abc123?view=1");
    for (const outside of ["https://elsewhere.example", "//elsewhere.example", "javascript:alert(1)", "#//x y"]) {
      assert.equal((await link(outside)).searchParams.get("open"), null, outside);
    }
    assert.equal((await exchange({ code: codeOf(await make(ada, "ada")) })).status, 200);
  });
}
