import { API } from "./api.ts";
import type { EventDefinition } from "./event.ts";
import type { User } from "./api.ts";
import type { WorkspaceSummary } from "./organization.ts";
import { SESSION_RESOURCE } from "./session-control.ts";

/*
 * What the desktop client, the page and the server say to each other before the desktop is signed in (DT1, decision
 * 0137): what an address answers, and the hand-over of a session by a one-time code. Once it holds its session, the
 * desktop calls what every client calls. The rules are in apps/desktop/DESIGN.md.
 */

/** The version of what a desktop client relies on. A client that does not speak it says which side is older. */
export const DESKTOP_PROTOCOL = 1;
/** The address scheme the installed client registers: `open-workspace://connect?server=…&code=…&open=…`. */
export const DESKTOP_SCHEME = "open-workspace";
/** How the client begins its `User-Agent`, followed by `/` and its version. */
export const DESKTOP_AGENT = "OpenWorkspaceDesktop";
/** How long a code may wait to be exchanged: as long as an app's authorization code. */
export const DESKTOP_CODE_LIFE = 5 * 60 * 1000;
/** Whether an organization's people may connect the desktop client. */
export const DESKTOP_ACCESS = "identity.desktopAccess";

export const desktopRoutes = {
  /** GET, without signing in: what is at this address, as a `DesktopInfo`. */
  info: `${API}/desktop`,
  /** POST a `DesktopCodeRequest`, by the page for the person who is signed in: answers `{ address }` to open. */
  code: `${API}/desktop/code`,
  /** POST a `DesktopExchange`, by the desktop: starts its session, as a cookie, and answers a `DesktopConnection`. */
  session: `${API}/desktop/session`,
  /** The page's address where a person answers a computer that asks. */
  page: "#/desktop",
} as const;

export interface DesktopInfo {
  product: "open-workspace";
  /** The server's version, for a message that says which side is older. */
  version: string;
  desktop: number;
  /** Whether people sign in here. Without accounts everyone is the one local person and no code is needed. */
  signIn: boolean;
  /** The WebSocket subprotocols the server speaks. */
  protocols: string[];
}

export interface DesktopCodeRequest {
  /** The account and the organization that were on the screen. An answer that names others connects nothing. */
  account: string;
  workspace: string;
  /** False: the person declined, and the desktop that asked is told so. */
  approve: boolean;
  /** Set when a desktop asked: where it listens on this computer, its state, and the S256 challenge of its secret. */
  desktop?: { port: number; state: string; challenge: string };
  /** The page's address to open in the desktop, as `#/…`. */
  open?: string;
}

export const desktopSystems = ["macos", "windows", "linux"] as const;
export type DesktopSystem = typeof desktopSystems[number];

export interface DesktopExchange {
  code: string;
  /** The secret the challenge was made from. Sent when the desktop asked, and only then. */
  verifier?: string;
  client: { version: string; system: DesktopSystem };
}

export interface DesktopConnection {
  user: User;
  workspace?: WorkspaceSummary;
  /** When the session ends by itself. An organization may end it earlier. */
  endsAt: number;
}

/** Why a connection was refused, for a client that says it in its own language. */
export type DesktopRefusal = "code" | "off" | "encryption" | "address" | "session";

export const desktopEvents = {
  connected: {
    type: "identity.desktop.connected", version: 1, resource: SESSION_RESOURCE,
    description: "A member connected the desktop client on a computer: it has a session of theirs, made from the one they were signed in with on the page.",
    data: {
      type: "object", additionalProperties: false, required: ["user", "system", "version"],
      properties: {
        user: { type: "string", description: "The member's user id." },
        system: { type: "string", enum: [...desktopSystems], description: "The computer's system, as the client named it." },
        version: { type: "string", description: "The client's version." },
      },
    },
  },
} satisfies Record<string, EventDefinition>;
