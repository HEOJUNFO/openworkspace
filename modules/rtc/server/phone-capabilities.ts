import { phoneCodecs } from "@open-workspace/core/phone";
import type { JsonSchema } from "@open-workspace/core/capability";
import type { Capability } from "@open-workspace/server-core/capabilities";
import type { PhoneService, Control, SettingsInput } from "./phone.ts";

const text = (maxLength: number, minLength = 0) => ({ type: "string", minLength, maxLength });
const flag = { type: "boolean" };
const integer = (minimum: number, maximum: number) => ({ type: "integer", minimum, maximum });
const array = (items: JsonSchema, maxItems: number) => ({ type: "array", items, maxItems });
const fields = (properties: Record<string, JsonSchema>, required = Object.keys(properties)): JsonSchema & { type: "object" } =>
  ({ type: "object", additionalProperties: false, required, properties });
const user = text(256, 1), device = text(80, 16);
const line = {
  id: text(64), name: text(80, 1), provider: { enum: ["twilio", "telnyx", "sip"] }, server: text(253, 1),
  transport: { enum: ["udp", "tcp", "tls"] }, auth: { enum: ["digest", "ip", "both", "register"] },
  username: text(100), number: text(18, 1), recipient: text(256), callers: array(user, 1000),
  prefixes: array(text(16), 64), peers: array(text(64), 128), pcma: flag, office: flag, paused: flag,
  maxMinutes: integer(1, 1440), concurrency: integer(1, 256),
};
const configuration = {
  revision: integer(0, 2147483647), enabled: flag,
  extensions: array(fields({ user, number: text(8, 4) }), 1000),
  retention: integer(1, 3650), lines: array(fields({ ...line, connection: text(64), group: array(user, 31),
    region: { enum: ["", "US", "CN"] }, codec: { enum: [...phoneCodecs] }, secure: flag, password: text(1024), hasPassword: flag }, Object.keys(line)), 32),
};
const session = "Requires an interactive browser with the active participant's media session.";
const browser = { channels: ["http"], leftOut: { mcp: session, cli: session, automation: session } } as const;
const read = { module: "rtc", version: 1, requires: { scopes: ["read"] }, openWorld: false, execution: "inline",
  channels: ["http", "mcp", "cli", "automation"], kind: "query", effect: "none", idempotent: true } as const;
const write = { ...read, ...browser, requires: { scopes: ["write"] }, kind: "command", effect: "write", idempotent: false } as const;
const admin = { ...browser, administrative: true, acts: [{ act: "edit", resource: "workspace.module" }] } as const;
const output = { type: "object", additionalProperties: true, description: "Only the phone information authorized for the person and organization." };
export function phoneCapabilities(service: PhoneService): Capability[] {
  const status: Capability<{ device?: string }> = {
    definition: { ...read, id: "rtc.phone.status", description: "Get the current member's extension, available lines and ringing or active telephone call.",
      acts: [{ act: "read", resource: "workspace.module" }], input: fields({ device }, []), output },
    run: (input, ctx) => service.status(ctx, input.device),
  };
  const history: Capability<{ before?: number }> = {
    definition: { ...read, id: "rtc.phone.history", description: "List recent telephone calls visible to the current participant before a timestamp.",
      acts: [{ act: "read", resource: "workspace.module" }], input: fields({ before: integer(0, Number.MAX_SAFE_INTEGER) }, []), output },
    run: (input, ctx) => service.history(ctx, input.before),
  };
  const settings: Capability = {
    definition: { ...read, ...admin, id: "rtc.phone.settings", description: "Inspect organization extensions, carrier assignments and service health without connection passwords.",
      input: fields({}), output },
    run: (_, ctx) => service.read(ctx),
  };
  const configure: Capability<Record<string, unknown> & SettingsInput & { check?: boolean }> = {
    definition: { ...write, ...admin, id: "rtc.phone.configure", openWorld: true,
      description: "Check or publish telephone extensions for active employees and SIP lines. Temporary sign-ins can use internal extensions only. Checking never calls a number.",
      input: fields({ ...configuration, terminate: flag, check: flag, probe: text(64, 1) }, Object.keys(configuration)), output },
    retainResult: false,
    run: (input, ctx) => service.configure(ctx, input, !!input.check),
  };
  const prepare: Capability<{ number: string; device: string; line?: string }> = {
    definition: { ...read, id: "rtc.phone.prepare", description: "Resolve an allowed telephone destination and caller number for review without dialing.",
      acts: [{ act: "read", resource: "workspace.module" }], input: fields({ number: text(48, 1), device, line: text(64) }, ["number", "device"]), output },
    retainResult: false,
    run: (input, ctx) => service.prepare(ctx, input.number, input.device, input.line),
  };
  const control: Capability<Control & Record<string, unknown>> = {
    definition: { ...write, id: "rtc.phone.control", openWorld: true,
      acts: [{ act: "edit", resource: "workspace.module", reaches: ["outside"] }],
      description: "Start a confirmed phone preview, answer or decline an incoming call, hold, resume, transfer to an extension, renegotiate audio or end this device's call. External calls may incur charges.",
      input: fields({ action: { enum: ["start", "answer", "decline", "end", "hold", "resume", "transfer", "retune"] }, target: user, id: text(80, 1), device, sdp: text(65536) }, ["action", "id", "device"]), output },
    retainResult: false,
    run: (input, ctx) => service.control(ctx, input),
  };
  return [status, history, settings, configure, prepare, control];
}
