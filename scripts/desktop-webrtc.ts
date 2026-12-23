/*
 * The library that carries the desktop client's calls (decision 0138): LiveKit's build of WebRTC for one system, taken
 * from its release and held to the checksum below. The build of `webrtc-sys` would fetch it too, but checks nothing.
 *
 *   node scripts/desktop-webrtc.ts [<system>-<arch>]    fetches it once and prints the folder for LK_CUSTOM_WEBRTC
 *
 * In a workflow of GitHub it also sets LK_CUSTOM_WEBRTC for the steps that follow.
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, createReadStream, createWriteStream, existsSync, mkdirSync, readFileSync, renameSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { Readable, Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

/** The release belongs to one version of the crate that names it: both go up together. */
const RELEASE = { crate: "webrtc-sys-build", version: "0.3.22", tag: "webrtc-a6e4448" };
const SHA256: Record<string, string> = {
  "mac-arm64": "60a360bf5789ba95d3291b5f6686c4356cf64592f4bd41373ee59c6f45044546",
  "mac-x64": "201fcf2792e0a76bb8a33d3d64f455fbb1984b1da48dadb3ae812352966f229a",
  "win-x64": "464c2aff2ff84f78e08c205a21cff82ef093a2532cf0bd800bb34347a0f0360c",
  "win-arm64": "c261d5a05b6f9ae0daca9dcfd2e55cf64ea34a013f452c14f923c71c9120c030",
  "linux-x64": "f132b5744dc5b3d0a4a5cf5e06b8331a0a71fc955e73901cacb9f0ca027031fa",
  "linux-arm64": "a64d2f14e125e51ceb7a855527401df0d3fce21772c67e2aef95afff0caebdf3",
};
const here = `${({ darwin: "mac", win32: "win" } as Record<string, string>)[process.platform] ?? process.platform}-${process.arch}`;

async function sha256(file: string) {
  const hash = createHash("sha256");
  for await (const part of createReadStream(file)) hash.update(part as Buffer);
  return hash.digest("hex");
}

/** The folder of the library for a system, fetched if it is not there. One that is named by the environment is used. */
export async function webrtc(system = here): Promise<string> {
  if (process.env.LK_CUSTOM_WEBRTC) return process.env.LK_CUSTOM_WEBRTC;
  const expected = SHA256[system];
  if (!expected) throw new Error(`There is no library for ${system}. Known are ${Object.keys(SHA256).join(", ")}.`);
  const lock = readFileSync(fileURLToPath(new URL("../apps/desktop/Cargo.lock", import.meta.url)), "utf8").replace(/\r\n/g, "\n");
  if (!lock.includes(`name = "${RELEASE.crate}"\nversion = "${RELEASE.version}"\n`)) throw new Error(`The client is not built with ${RELEASE.crate} ${RELEASE.version} any more: name its release and the checksums in scripts/desktop-webrtc.ts.`);

  const kept = join(process.env.OWS_WEBRTC_CACHE ?? join(homedir(), ".cache", "open-workspace"), RELEASE.tag);
  const folder = join(kept, `${system}-release`);
  if (existsSync(join(folder, "webrtc.ninja"))) return folder;
  const name = `webrtc-${system}-release.zip`, archive = join(kept, `${name}.${process.pid}`), unpacked = join(kept, `${system}.${process.pid}`);
  mkdirSync(unpacked, { recursive: true });
  try {
    const url = `https://github.com/livekit/rust-sdks/releases/download/${RELEASE.tag}/${name}`;
    const answer = await fetch(url);
    if (!answer.ok || !answer.body) throw new Error(`${url} answers ${answer.status}.`);
    const whole = Number(answer.headers.get("content-length"));
    console.error(`Fetching ${name}, ${(whole / 1e6).toFixed(0)} MB …`);
    let read = 0;
    const counted = new Transform({ transform(part: Buffer, _, done) { read += part.length; done(null, part); } });
    await pipeline(Readable.fromWeb(answer.body as Parameters<typeof Readable.fromWeb>[0]), counted, createWriteStream(archive));
    const found = await sha256(archive);
    if (found !== expected) throw new Error(`${name} is not the file it should be: its checksum is ${found} after ${read} bytes.`);
    // Windows has no unzip, and its tar reads zip files.
    if (process.platform === "win32") execFileSync(join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe"), ["-xf", archive, "-C", unpacked], { stdio: "inherit" });
    else execFileSync("unzip", ["-q", archive, "-d", unpacked], { stdio: "inherit" });
    rmSync(folder, { recursive: true, force: true });
    renameSync(join(unpacked, `${system}-release`), folder);
  } finally {
    rmSync(archive, { force: true });
    rmSync(unpacked, { recursive: true, force: true });
  }
  return folder;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const folder = await webrtc(process.argv[2]);
  if (process.env.GITHUB_ENV) appendFileSync(process.env.GITHUB_ENV, `LK_CUSTOM_WEBRTC=${folder}\n`);
  console.log(folder);
}
