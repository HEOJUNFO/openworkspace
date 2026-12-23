// The workspace API owns the child process. The launcher only enrolls a local release.
import { existsSync } from "node:fs";
import { createHash, randomUUID } from "node:crypto";
import { chmod, copyFile, mkdir, readFile, rename, unlink, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const executable = process.platform === "win32" ? "open-workspace-phone.exe" : "open-workspace-phone";
const digest = async file => createHash("sha256").update(await readFile(file)).digest("hex");
const directory = data => join(data, "phone");
const marker = data => join(directory(data), "installation.json");
const installed = (data, hash) => join(directory(data), hash, executable);

async function installation(data) {
  try {
    const record = JSON.parse(await readFile(marker(data), "utf8"));
    if (!/^[a-f0-9]{64}$/.test(record.current) || (record.previous && !/^[a-f0-9]{64}$/.test(record.previous))) {
      throw new Error("Invalid phone installation record.");
    }
    return record;
  } catch (error) {
    if (error.code === "ENOENT") return undefined;
    throw error;
  }
}

export async function enrollPhone(data, { binary, sha256, rollback, disable } = {}) {
  const prior = await installation(data);
  if (disable) {
    if (prior) await unlink(marker(data));
    return;
  }
  const service = fileURLToPath(new URL("../../../services/phone/", import.meta.url));
  const built = join(service, executable);
  const source = rollback ? prior?.previous && installed(data, prior.previous) :
    binary ? resolve(binary) : existsSync(built) ? built : join(service, "target", "release", executable);
  if (!source) throw new Error("No previous phone release is available.");
  const hash = await digest(source).catch(() => { throw new Error("Build services/phone in release mode or specify --binary FILE."); });
  if (rollback ? hash !== prior.previous : sha256 && sha256.toLowerCase() !== hash) throw new Error("Phone binary checksum mismatch.");
  const home = join(directory(data), hash);
  await mkdir(home, { recursive: true, mode: 0o700 });
  const dest = installed(data, hash);
  if (source !== dest) {
    const staged = join(home, randomUUID());
    await copyFile(source, staged);
    await chmod(staged, 0o700);
    if (await digest(staged) !== hash) throw new Error("The phone binary changed while installing.");
    await rename(staged, dest);
  }
  const hello = spawnSync(dest, [], { env: {}, timeout: 10000, encoding: "utf8", input: JSON.stringify({ request: 1, op: "init", version: 2 }) + "\n" });
  if (hello.status !== 0 || JSON.parse(hello.stdout).data?.version !== 2) throw new Error("Incompatible OWS Phone binary.");
  const stage = join(directory(data), randomUUID());
  await writeFile(stage, JSON.stringify({ current: hash, previous: prior?.current === hash ? prior.previous : prior?.current }), { flag: "wx", mode: 0o600 });
  await rename(stage, marker(data));
}

export async function loadPhone(data, env) {
  if (env.WORKSPACE_PHONE_BINARY) return;
  const record = await installation(data);
  if (!record) return;
  const path = installed(data, record.current);
  if (await digest(path) !== record.current) throw new Error("Phone binary checksum mismatch.");
  env.WORKSPACE_PHONE_BINARY = path;
}
