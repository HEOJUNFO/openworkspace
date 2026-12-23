import type { PhoneCodec } from "@open-workspace/core/phone";
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import type { Config } from "@open-workspace/server-core/config";
import { WorkspaceError } from "@open-workspace/core/errors";

export interface EngineEvent {
  status?: number;
  detail?: string;
  mediaError?: boolean;
  codec?: PhoneCodec;
  event: "rejected" | "retune" | "incoming" | "registration" | "connected" | "failed" | "ended" | "offline";
  call: string;
  line: string;
  from?: string;
  ok?: boolean;
  tones?: boolean;
}

export interface PhoneEngine {
  request<T = unknown>(op: string, args: object): Promise<T>;
  close(): void;
}

export const unavailable = () => new WorkspaceError("unavailable", "The business phone service is unavailable.");

/** The Rust process inherits only its pipes. No public control port or server credentials. */
export function nativePhone(config: NonNullable<Config["phone"]>, notify: (event: EngineEvent) => void): PhoneEngine {
  const proc = spawn(config.binary, [], { env: {}, stdio: ["pipe", "pipe", "ignore"] });
  const waiting = new Map<number, (data?: unknown) => void>();
  let next = 0, closed = false;
  function stop() {
    if (closed) return;
    closed = true;
    for (const fail of waiting.values()) fail();
    proc.kill();
    notify({ event: "offline", call: "", line: "" });
  }
  proc.once("error", stop);
  proc.once("exit", stop);
  proc.stdin.once("error", stop);
  createInterface({ input: proc.stdout }).on("line", line => {
    try {
      const message = JSON.parse(line);
      if (message.event) notify(message);
      else waiting.get(message.request)?.(message.data);
    } catch { stop(); }
  });
  return {
    close: stop,
    request<T>(op: string, args: object) {
      return new Promise<T>((resolve, reject) => {
        if (closed || waiting.size >= 64) return reject(unavailable());
        const id = ++next;
        const timer = setTimeout(stop, 12_000);
        waiting.set(id, data => {
          clearTimeout(timer);
          waiting.delete(id);
          if (data === undefined) reject(unavailable());
          else resolve(data as T);
        });
        proc.stdin.write(JSON.stringify({ ...args, op, request: id }) + "\n");
      });
    },
  };
}
