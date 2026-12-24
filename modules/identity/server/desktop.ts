import { createHash, randomBytes, randomUUID } from "node:crypto";
import type { IncomingMessage } from "node:http";
import type { FastifyInstance, FastifyReply } from "fastify";
import type { ConfigDefinition } from "@open-workspace/core/configuration";
import type { ExecutionContext } from "@open-workspace/core/context";
import { DESKTOP_ACCESS, DESKTOP_AGENT, DESKTOP_CODE_LIFE, DESKTOP_SCHEME, desktopEvents, desktopRoutes, desktopSystems, type DesktopCodeRequest, type DesktopConnection, type DesktopExchange, type DesktopRefusal } from "@open-workspace/core/desktop";
import { isWorkspaceError } from "@open-workspace/core/errors";
import type { WorkspaceSummary } from "@open-workspace/core/organization";
import { SESSION_RESOURCE } from "@open-workspace/core/session-control";
import type { AuditRepository } from "@open-workspace/server-core/audit";
import type { ConfigurationService } from "@open-workspace/server-core/config/service";
import { cookie } from "@open-workspace/server-core/cookies";
import type { Events } from "@open-workspace/server-core/events";
import { chosen, type Memberships } from "@open-workspace/server-core/memberships";
import { BoundedRateLimiter, clientIpAddress, parseTrustedProxies, type TransportRequest } from "@open-workspace/server-core/transport";
import type { AccountsRepository, SessionHolder } from "./repository.ts";

/*
 * The desktop client's way in (DT1, decision 0138; apps/desktop/DESIGN.md, "Handing the session over"). A person who
 * is signed in on the page connects a computer: the page asks for a one-time code, and the desktop exchanges it for a
 * session of its own. The desktop is the person themselves, as a browser of theirs is, so it holds a session and not
 * an app's grant, and every rule for the person holds without an exception anywhere.
 *
 * The new session is the old sign-in on one more device: it keeps the time, the way and the end of the one it was made
 * from, so that a hand-over neither lengthens a session nor stands in for a second step. A code is kept as its hash
 * among the sign-in attempts, which are handed out once.
 */

/** What an exchanged or a declined connection is recorded as: signing in is no capability. */
export const DESKTOP_CONNECT_AUDIT = "identity.desktop.connect";
const METHOD = "desktop";
const CODES_A_MINUTE = 20;
const EXCHANGES_A_MINUTE = 60;

export const desktopSettings: ConfigDefinition[] = [{
  key: DESKTOP_ACCESS, version: 1, type: "boolean", label: "People may use the desktop client",
  description: "When on, a person who is signed in on the page may connect the desktop client on their computer, which then has a session of theirs. When off, no computer can be connected and connected ones stop at their next call.",
  default: true, scopes: ["organization"], effect: "live",
}];

/** What a code stands for, kept with its hash. Nothing in it signs anybody in. */
interface Memo { session: string; user: string; workspace: string; challenge?: string }

const digest = (value: string) => createHash("sha256").update(value).digest("hex");
const named = (request: IncomingMessage | undefined) => String(request?.headers["user-agent"] ?? "").startsWith(`${DESKTOP_AGENT}/`);

export interface DesktopOptions {
  repository: AccountsRepository;
  memberships: Memberships;
  configuration?: ConfigurationService;
  events?: Events;
  audit?: AuditRepository;
  cookieName: string;
  secure: boolean;
  sessionId(token: string): string;
  /** The person a request's session is, once it owes nothing and is not the set-up link's. */
  holderOf(request: IncomingMessage): Promise<(SessionHolder & { token: string }) | undefined>;
  /** What the session `holder` is still owes the organization, asked again when the code is exchanged. */
  owes(holder: SessionHolder, organization: string): Promise<boolean>;
  /** Whether that session has ended for the organization it works in, by its age or an administrator's sign-out. */
  outlived(holder: SessionHolder, now: number, organization: string): Promise<boolean | "unknown">;
  pageOrigin(request: IncomingMessage): string | undefined;
  /** Takes only an address inside the page. */
  inside(value: unknown): string;
  requireEncrypted(workspace: string, request: TransportRequest | undefined): Promise<void>;
  trustedProxies: readonly string[];
}

export function desktopSessions(options: DesktopOptions) {
  const { repository, memberships, events, audit } = options;
  const trusted = parseTrustedProxies(options.trustedProxies);
  const limiter = new BoundedRateLimiter({ windowMs: 60_000, maxBuckets: 10_000 });

  /** Whether the organization lets its people use the desktop. Where that cannot be read, the desktop is nobody. */
  async function allowed(organization: string) {
    if (!options.configuration) return true;
    try { return await options.configuration.value<boolean>(DESKTOP_ACCESS, { organization }) !== false; } catch { return false; }
  }
  const refuse = (reply: FastifyReply, status: number, reason: DesktopRefusal, message: string) =>
    reply.code(status).send({ code: status === 400 ? "invalid_input" : status === 429 ? "rate_limited" : status === 503 ? "unavailable" : "forbidden", reason, message });
  /** One answer for whatever is wrong with a code, so that it tells nobody which part was right. */
  const badCode = (reply: FastifyReply) => refuse(reply, 400, "code", "This code cannot be used. Connect the computer again from the workspace.");
  /**
   * The organization's own rules on a connection, the same when the code is made and when it is exchanged. It says why
   * and leaves the answer to the route: a reply handed on by an async function is awaited until it was sent and is
   * then undefined, so the route would go on.
   */
  async function barred(workspace: WorkspaceSummary, request: IncomingMessage): Promise<[status: number, reason: DesktopRefusal, message: string] | undefined> {
    if (!await allowed(workspace.id)) return [403, "off", `${workspace.name} does not allow the desktop client.`];
    try { await options.requireEncrypted(workspace.id, request); } catch (error) {
      if (!isWorkspaceError(error)) throw error;
      return [error.code === "unavailable" ? 503 : 403, "encryption", error.message];
    }
    return undefined;
  }
  const record = (person: ExecutionContext["actor"], workspace: string, requestId: string, outcome: "done" | "forbidden", detail: Record<string, unknown>) =>
    audit?.add({
      id: randomUUID(), workspace, at: Date.now(), actor: person, channel: "page", capability: DESKTOP_CONNECT_AUDIT, outcome, requestId,
      operation: { service: "identity", resource: { workspace, type: SESSION_RESOURCE, id: person.id }, ...detail },
    }).catch(() => undefined);
  const over = (reply: FastifyReply, key: string, limit: number) => {
    const checked = limiter.check(key, limit);
    return checked.allowed ? undefined : refuse(reply.header("Retry-After", String(checked.retryAfterSeconds)), 429, "code", "Too many attempts. Wait a minute and try again.");
  };

  return {
    /** Whether a request names itself as the desktop where the organization has turned it off. */
    async shut(request: IncomingMessage | undefined, organization: string | undefined) {
      return named(request) && organization !== undefined && !await allowed(organization);
    },

    serve(app: FastifyInstance) {
      app.post<{ Body: DesktopCodeRequest }>(desktopRoutes.code, {
        bodyLimit: 16 * 1024,
        schema: {
          summary: "Connect a computer", hide: true, tags: ["identity"],
          description: "The page's own step: makes the one-time code a desktop client exchanges for a session of the signed-in person.",
          body: {
            type: "object", additionalProperties: false, required: ["account", "workspace", "approve"],
            properties: {
              account: { type: "string", maxLength: 200 }, workspace: { type: "string", maxLength: 200 }, approve: { type: "boolean" },
              open: { type: "string", maxLength: 2048 },
              desktop: {
                type: "object", additionalProperties: false, required: ["port", "state", "challenge"],
                properties: {
                  port: { type: "integer", minimum: 1024, maximum: 65535 },
                  state: { type: "string", pattern: "^[A-Za-z0-9_-]{16,128}$" },
                  challenge: { type: "string", pattern: "^[A-Za-z0-9_-]{43}$" },
                },
              },
            },
          },
        },
      }, async (request, reply) => {
        reply.header("Cache-Control", "no-store");
        const origin = options.pageOrigin(request.raw);
        if (!origin || request.headers.origin !== origin) return refuse(reply, 403, "address", "Only the workspace's own page connects a computer.");
        const holder = await options.holderOf(request.raw);
        if (!holder) return refuse(reply, 403, "session", "Sign in to use the workspace.");
        const workspace = chosen(await memberships.of(holder.user.id), holder.workspace);
        // An answer is for the account and the organization that were on the screen, as an app's consent is.
        if (!workspace || request.body.account !== holder.user.id || request.body.workspace !== workspace.id) {
          return refuse(reply, 403, "session", "The account or the organization has changed since this page was shown. Load it again.");
        }
        const limited = over(reply, `code:${holder.user.id}`, CODES_A_MINUTE);
        if (limited) return limited;
        const asked = request.body.desktop;
        const back = (values: Record<string, string>) => `http://127.0.0.1:${asked!.port}/connected?${new URLSearchParams({ ...values, state: asked!.state })}`;
        const actor: ExecutionContext["actor"] = { id: holder.user.id, name: holder.user.name, kind: "person" };
        if (!request.body.approve) {
          await record(actor, workspace.id, request.id, "forbidden", { decision: "denied" });
          return reply.send({ address: asked ? back({ error: "declined" }) : `${origin}/` });
        }
        const refusal = await barred(workspace, request.raw);
        if (refusal) {
          await record(actor, workspace.id, request.id, "forbidden", { decision: "policy" });
          return refuse(reply, ...refusal);
        }
        const code = randomBytes(32).toString("base64url");
        const memo: Memo = { session: options.sessionId(holder.token), user: holder.user.id, workspace: workspace.id, ...(asked ? { challenge: asked.challenge } : {}) };
        await repository.putAttempt({ state: digest(code), method: METHOD, memo: JSON.stringify(memo), returnTo: "", createdAt: Date.now() });
        if (asked) return reply.send({ address: back({ code }) });
        const open = options.inside(request.body.open);
        return reply.send({ address: `${DESKTOP_SCHEME}://connect?${new URLSearchParams({ server: origin, account: holder.user.email ?? holder.user.name, code, ...(open ? { open } : {}) })}` });
      });

      app.post<{ Body: DesktopExchange }>(desktopRoutes.session, {
        bodyLimit: 4 * 1024,
        schema: {
          summary: "Start a desktop client's session", tags: ["identity"],
          description: "Exchanges the one-time code a person's page made for a session of the desktop client. The session comes as a cookie. Refused to a browser.",
          body: {
            type: "object", additionalProperties: false, required: ["code", "client"],
            properties: {
              code: { type: "string", pattern: "^[A-Za-z0-9_-]{43}$" }, verifier: { type: "string", pattern: "^[A-Za-z0-9_-]{43,128}$" },
              client: {
                type: "object", additionalProperties: false, required: ["version", "system"],
                properties: { version: { type: "string", pattern: "^[0-9A-Za-z.+-]{1,40}$" }, system: { type: "string", enum: [...desktopSystems] } },
              },
            },
          },
        },
      }, async (request, reply) => {
        reply.header("Cache-Control", "no-store");
        // A script in the page can make a code; it must not be able to turn one into a token it can read or keep.
        if (request.headers.origin !== undefined || request.headers["sec-fetch-site"] !== undefined) return refuse(reply, 403, "address", "Only the desktop client exchanges a code.");
        const limited = over(reply, `exchange:${clientIpAddress(request.raw, trusted)}`, EXCHANGES_A_MINUTE);
        if (limited) return limited;
        const { code, verifier, client } = request.body;
        const now = Date.now();
        const attempt = await repository.takeAttempt(digest(code));
        if (!attempt || attempt.method !== METHOD || now - attempt.createdAt > DESKTOP_CODE_LIFE) return badCode(reply);
        const memo = JSON.parse(attempt.memo) as Memo;
        const proof = verifier === undefined ? undefined : createHash("sha256").update(verifier).digest("base64url");
        if (memo.challenge !== proof) return badCode(reply);
        // The sign-in it was made from must still stand: signed out, outlived or removed since, it hands nothing over.
        const holder = await repository.session(memo.session, now);
        const parent = holder && (await repository.sessionsOf(memo.user, now)).find((entry) => entry.id === memo.session);
        const workspace = holder && (await memberships.of(memo.user)).find((entry) => entry.id === memo.workspace);
        if (!holder || holder.user.id !== memo.user || !parent || !workspace) return badCode(reply);
        if (await options.outlived(holder, now, workspace.id) || await options.owes(holder, workspace.id)) return badCode(reply);
        const actor: ExecutionContext["actor"] = { id: holder.user.id, name: holder.user.name, kind: "person" };
        const refusal = await barred(workspace, request.raw);
        if (refusal) {
          await record(actor, workspace.id, request.id, "forbidden", { decision: "policy", system: client.system, version: client.version });
          return refuse(reply, ...refusal);
        }

        const token = randomBytes(32).toString("base64url");
        const id = options.sessionId(token);
        const agent = `${DESKTOP_AGENT}/${client.version} (${client.system})`;
        await repository.atomically(async (store) => {
          await store.putSession(id, memo.user, parent.createdAt, parent.expiresAt, agent, holder.method);
          await store.setSessionWorkspace(id, workspace.id);
        });
        await record(actor, workspace.id, request.id, "done", { system: client.system, version: client.version });
        await events?.publish({ workspace: workspace.id, role: workspace.role, actor, scopes: ["read", "write"], channel: "page", requestId: request.id },
          desktopEvents.connected.type, { user: memo.user, system: client.system, version: client.version }, { subject: memo.user });
        const answer: DesktopConnection = { user: holder.user, workspace, endsAt: parent.expiresAt };
        return reply.header("Set-Cookie", cookie(options.cookieName, token, { seconds: Math.max(1, Math.floor((parent.expiresAt - now) / 1000)), secure: options.secure })).send(answer);
      });
    },
  };
}
