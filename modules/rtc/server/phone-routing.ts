import { publicNumber, type PhoneCodec } from "@open-workspace/core/phone";
import { isIP } from "node:net";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { Config } from "@open-workspace/server-core/config";

export type Installation = NonNullable<Config["phone"]>;
export interface Extension { user: string; number: string }
export interface Line {
  connection?: string;
  codec?: PhoneCodec;
  region?: string;
  group?: string[];
  secure?: boolean;
  id: string;
  name: string;
  provider: "twilio" | "telnyx" | "sip";
  server: string;
  transport: "udp" | "tcp" | "tls";
  auth: "digest" | "ip" | "both" | "register";
  username: string;
  secret?: string;
  number: string;
  recipient: string;
  callers: string[];
  prefixes: string[];
  peers: string[];
  pcma: boolean;
  office: boolean;
  paused: boolean;
  maxMinutes: number;
  concurrency: number;
}
export interface Settings { revision: number; enabled: boolean; extensions: Extension[]; initialized?: string[]; lines: Line[]; retention: number }
export interface Destination { number: string; line?: string; recipient?: string; from: string }
export const invalid = (reason: string) => new WorkspaceError("invalid_input", reason);
export const denied = () => new WorkspaceError("forbidden", "This phone route is unavailable to you.");
export const conflict = () => new WorkspaceError("conflict", "The line or call changed. Check it again before continuing.");
export const emptySettings = (): Settings => ({ revision: 0, enabled: false, extensions: [], lines: [], retention: 90 });
const serviceCode = /^(?:000|100|101|102|110|112|119|120|122|911|999|988|911[0-9]*|999[0-9]*)$/;
const national = /^\+[1-9]\d{6,14}$/;
const extension = /^[1-9]\d{2,7}$/;
const restricted = /^\+(?:1900|1976|448[479]|449|979|870|881|882|883)/;

function peer(value: string) {
  const [address, bits, extra] = value.split("/");
  return extra === undefined && isIP(address) && /^\d+$/.test(bits) && Number(bits) > 0 && Number(bits) <= (isIP(address) === 4 ? 32 : 128);
}

export const keyOf = (line: Line) => line.connection || line.id;
export const codecOf = (line?: Line): PhoneCodec => line?.codec ?? (line?.pcma ? "pcma" : "pcmu");
export const regionOf = (line: Line) => line.region ?? (line.number.startsWith("+1") ? "US" : line.number.startsWith("+86") ? "CN" : "");
export const recipients = (line: Line) => line.recipient ? [line.recipient, ...line.group ?? []] : [];

export function connections(lines: Line[]) {
  const groups = new Map<string, Line[]>();
  for (const line of lines) {
    const key = keyOf(line);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key)!.push(line);
  }
  return groups;
}

export function account(line: Line) {
  const { provider, server, transport, auth, username, secret, peers, secure, office } = line;
  const codec = codecOf(line);
  return { provider, server, transport, auth, username, secret, peers, secure: !!secure, office, codec, pcma: codec === "pcma" };
}

// Persist the account once. Expand it at the capability boundary for legacy line editors.
export function encodeSettings(settings: Settings) {
  const accounts = [...connections(settings.lines)].map(([id, [line]]) => ({ id, ...account(line) }));
  const lines = settings.lines.map(line => {
    const { id, name, number, recipient, group, callers, prefixes, paused, maxMinutes, concurrency, region } = line;
    return { id, name, number, recipient, group, callers, prefixes, paused, maxMinutes, concurrency, region, connection: keyOf(line) };
  });
  return JSON.stringify({ ...settings, accounts, lines });
}

export function decodeSettings(value: string): Settings {
  const { accounts, ...settings } = JSON.parse(value) as Settings & { accounts?: (ReturnType<typeof account> & { id: string })[] };
  return { ...settings, lines: settings.lines.map(line => {
    const source = accounts?.find(a => a.id === line.connection);
    if (accounts && !source) throw invalid("Missing SIP account.");
    return { ...source, ...line, connection: keyOf(line) };
  }) };
}

export function validateLine(line: Line, installation: Installation) {
  const host = line.server.toLowerCase();
  if (line.secure && line.transport !== "tls") throw invalid("Choose TLS for encrypted media.");
  if (line.recipient && line.transport === "tls" && !(installation.tlsBind && installation.tlsCert && installation.tlsKey)) {
    throw invalid("Configure the secure SIP listener and certificate first.");
  }
  const members = recipients(line);
  if (!line.recipient && line.group?.length || new Set(members).size !== members.length) throw invalid("Choose distinct recipients.");
  if (!installation.bind || !installation.media.length || !installation.hosts.includes(host)
    || !/^[a-z0-9.-]+(:[1-9]\d{0,4})?$/.test(host) || Number(host.split(":")[1]) > 65535) {
    throw invalid("Ask the operator to allow this SIP host and configure signaling and media.");
  }
  if (line.provider === "twilio" && (!/^[a-z0-9-]+(?:\.[a-z0-9-]+)*\.pstn\.twilio\.com(?::\d+)?$/.test(host) || line.auth === "register")) {
    throw invalid("Use the Twilio termination domain and IP or credential authentication.");
  }
  if (line.provider === "telnyx" && (!/^(?:[a-z0-9-]+\.)*sip\.telnyx\.com(?::\d+)?$/.test(host) || !["register", "ip"].includes(line.auth))) {
    throw invalid("Use the Telnyx SIP domain and a credential or IP connection.");
  }
  if (line.auth !== "ip" && (!/^[a-zA-Z0-9+._-]{1,100}$/.test(line.username) || !line.secret)) throw invalid("Supply this connection's SIP credentials.");
  if (line.office && line.provider !== "sip") throw invalid("Office dialing needs an office SIP connection.");
  if (!(line.office ? extension : national).test(line.number) || serviceCode.test(line.number)) throw invalid("Enter an authorized caller number.");
  if (line.recipient && (!line.peers.length || line.peers.some(p => !peer(p) || !installation.sources.includes(p)))) throw invalid("Choose trusted incoming signaling addresses.");
  if (!line.recipient && !line.callers.length) throw invalid("Choose a recipient or an authorized caller.");
  if (line.callers.length && (!line.prefixes.length || line.prefixes.some(p => !(line.office ? /^[1-9]\d{1,7}$/ : /^\+[1-9]\d{0,13}$/).test(p)))) {
    throw invalid("Set the allowed destination prefixes for this line.");
  }
}

export function resolveNumber(settings: Settings, user: string, input: string, lineId?: string): Destination {
  let number = input.replace(/[() .-]/g, "");
  const self = settings.extensions.find(e => e.user === user);
  if (!settings.enabled || !self || serviceCode.test(number) || restricted.test(number) || /^\d{11,15}$/.test(number) && restricted.test("+" + number)) throw denied();
  const local = settings.extensions.find(e => e.number === number);
  if (local) {
    if (lineId || user === local.user) throw denied();
    return { number, from: self.number, recipient: local.user };
  }
  const eligible = settings.lines.filter(line => {
    if (line.paused || lineId && line.id !== lineId || !line.callers.includes(user)) return false;
    const canonical = line.office ? number : publicNumber(number, regionOf(line));
    return (line.office ? extension : national).test(canonical) && !restricted.test(canonical)
      && line.prefixes.some(prefix => canonical.startsWith(prefix));
  });
  if (eligible.length !== 1) throw denied();
  const line = eligible[0];
  if (!line.office) number = publicNumber(number, regionOf(line));
  return { number, from: line.number, line: line.id };
}
