import { execFile, fork } from "node:child_process";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";
import { fetchNativeAsset } from "./native-download.ts";
import { recorderPrompt } from "./installer-messages.ts";
import { buildRecorderTools, codecNotice, downloadVerified, installCodec, recorderRelease, verifyCodec } from "./recorder-build.ts";

const run = promisify(execFile);
// Use the same ABI suffixes as the native Rust assets. A glibc build cannot be loaded on musl.
function hostPlatform() {
  const base = process.platform + "-" + process.arch;
  if (process.platform === "win32") return base + "-msvc";
  if (process.platform !== "linux") return base;
  const report = process.report.getReport() as { header?: { glibcVersionRuntime?: string } };
  return base + (report.header?.glibcVersionRuntime ? "-gnu" : "-musl");
}
const platform = hostPlatform();
export const recorderAsset = recorderRelease + "-" + platform + ".tar.gz";
const release = "https://github.com/dream-num/openworkspace/releases/download/" + recorderRelease;
type Environment = Record<string, string | undefined>;
export const recorderHome = (data: string) => join(data, "services", "recorder");
const disabled = (home: string) => join(home, "disabled");

export function recorderMode(env: Environment, settings?: Record<string, unknown>) {
  if (env.WORKSPACE_LOCAL_RECORDER?.trim().toLowerCase() === "off" || env.WORKSPACE_LOCAL_COMPANIONS?.trim().toLowerCase() === "off") return "off";
  if (env.WORKSPACE_RECORDING_URL?.trim() || env.WORKSPACE_RECORDING_SECRET?.trim() ||
    settings?.["recording.recorderUrl"] || settings?.["recording.recorderSecret"]) return "external";
  if (env.WORKSPACE_FFMPEG?.trim() && env.WORKSPACE_FFPROBE?.trim()) return "provided";
  return "local";
}

export function recorderDisabled(home: string) {
  return existsSync(disabled(home));
}

export function hasRecorderTools(home: string) {
  return existsSync(join(home, recorderRelease + "-" + platform));
}

type RecorderMode = ReturnType<typeof recorderMode>;
type RecorderChoice = {
  home: string;
  env: Environment;
  mode: RecorderMode;
  retry: string;
  ask?: (question: string) => Promise<string | undefined>;
  explicit?: boolean;
};

/** No answer in a batch install leaves the decision to the next person at a terminal. */
export async function chooseRecorder({ home, env, mode, retry, ask, explicit }: RecorderChoice): Promise<RecorderMode | "skip"> {
  if (mode !== "local" || explicit || env.WORKSPACE_LOCAL_RECORDER?.trim().toLowerCase() === "on") return mode;
  if (recorderDisabled(home)) return "off";
  if (env.CI || env.npm_config_offline === "true") return "skip";
  if (hasRecorderTools(home)) return "local";
  if (!ask) return "skip";
  const locale = env.LC_ALL || env.LC_MESSAGES || env.LANG || Intl.DateTimeFormat().resolvedOptions().locale;
  const answer = await ask(recorderPrompt(locale, retry, codecNotice));
  if (answer === undefined) return "skip";
  return /^(y|yes|是)$/i.test(answer.trim()) ? "local" : "off";
}

export function recorderEnabled(env: Environment, settings?: Record<string, unknown>) {
  const includes = (value: string | undefined, required: string) => !value?.trim() || value.split(",").some(id => id.trim() === required);
  const mode = recorderMode(env, settings);
  return includes(env.WORKSPACE_MODULES, "recording") && includes(env.WORKSPACE_ROLES, "api") && (mode === "local" || mode === "provided");
}

export function toolsAt(dir: string) {
  const tool = (name: string) => join(dir, "bin", name + (process.platform === "win32" ? ".exe" : ""));
  return { WORKSPACE_FFMPEG: tool("ffmpeg"), WORKSPACE_FFPROBE: tool("ffprobe") };
}

export async function verifyRecorderTools(tools: ReturnType<typeof toolsAt>) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => /^(PATH|SYSTEMROOT|WINDIR|TEMP|TMP|TMPDIR)$/i.test(key)));
  const options = { timeout: 10_000, windowsHide: true, env };
  for (const [name, path] of Object.entries({ ffmpeg: tools.WORKSPACE_FFMPEG, ffprobe: tools.WORKSPACE_FFPROBE })) {
    const { stdout } = await run(path, ["-version"], options);
    const license = await run(path, ["-L"], options);
    if (!stdout.startsWith(name + " version ") || !stdout.includes("configuration:") ||
        /--enable-(gpl|nonfree)\b/.test(stdout) || !license.stdout.includes("GNU Lesser General Public")) {
      throw new Error("The recorder requires working LGPL builds of ffmpeg and ffprobe.");
    }
  }
}

async function fetchRelease(dir: string, fetcher: typeof fetch) {
  if (platform.endsWith("-musl")) return false;
  const metadata = await fetcher("https://api.github.com/repos/dream-num/openworkspace/releases/tags/" + recorderRelease, { signal: AbortSignal.timeout(5000) });
  if ([403, 404, 429].includes(metadata.status)) return false;
  if (!metadata.ok) throw new Error(`Recorder release lookup failed (HTTP ${metadata.status}).`);
  const { assets } = await metadata.json() as { assets: { name: string; digest?: string }[] };
  const asset = assets.find(item => item.name === recorderAsset);
  if (!asset) return false;
  if (!asset.digest?.match(/^sha256:[0-9a-f]{64}$/)) throw new Error("No verified recorder tool archive for this platform.");
  const archive = join(dir, "tools.tar.gz");
  // The build recipe uses fixed deadlines for source builds. Installed binaries use idle timeouts instead.
  const download: typeof fetch = (url, init) => fetchNativeAsset(fetcher, url, 60_000, init?.redirect);
  await downloadVerified(download, release + "/" + recorderAsset, asset.digest.slice(7), archive);
  await run("tar", ["-xzf", "tools.tar.gz"], { cwd: dir });
  await rm(archive);
  await installCodec(dir, download);
  return true;
}

/** Publish the pair only after both executables passed verification. Never replace system tools. */
export async function installRecorderTools(home: string, mode: RecorderMode | "skip", fetcher: typeof fetch, log: (message: string) => void, build = false) {
  if (mode === "skip" || mode === "external") return;
  await mkdir(home, { recursive: true, mode: 0o700 });
  if (mode === "off") {
    if (!recorderDisabled(home)) await writeFile(disabled(home), "", { mode: 0o600 });
    return;
  }
  if (mode === "local") {
    log(codecNotice + " Disable with WORKSPACE_LOCAL_RECORDER=off. See OpenH264-BINARY-LICENSE.txt.");
    const target = join(home, recorderRelease + "-" + platform);
    const cached = existsSync(target);
    const usable = cached && await recorderTools(home, {}).then(() => true, () => false);
    if (!usable) {
      const stage = await mkdtemp(join(home, ".tools-"));
      try {
        if (build) {
          log("Building LGPL FFmpeg and ffprobe from verified sources (two jobs).");
          await buildRecorderTools(stage, fetcher);
        } else {
          log("Checking " + release + " for " + recorderAsset + ". The codec downloads separately from ciscobinary.openh264.org.");
          if (!await fetchRelease(stage, fetcher)) {
            throw new Error("No verified recorder archive available. Use pnpm recorder:install --build or ows install --build-recorder to build locally.");
          }
        }
        await verifyRecorderTools(toolsAt(stage));
        // Keep a damaged installation intact until its replacement has passed every check.
        if (cached) await rm(target, { recursive: true, force: true });
        try { await rename(stage, target); }
        catch (error) {
          if (!existsSync(target)) throw error;
          await recorderTools(home, {});
        }
      } finally { await rm(stage, { recursive: true, force: true }); }
    }
  }
  await rm(disabled(home), { force: true });
}

export async function recorderTools(home: string, env: Environment) {
  const dir = join(home, recorderRelease + "-" + platform);
  if (!env.WORKSPACE_FFMPEG?.trim() || !env.WORKSPACE_FFPROBE?.trim()) await verifyCodec(dir);
  const tools = toolsAt(dir);
  if (env.WORKSPACE_FFMPEG?.trim()) tools.WORKSPACE_FFMPEG = env.WORKSPACE_FFMPEG;
  if (env.WORKSPACE_FFPROBE?.trim()) tools.WORKSPACE_FFPROBE = env.WORKSPACE_FFPROBE;
  await verifyRecorderTools(tools);
  return tools;
}

/** The child binds loopback first and reports its actual port over IPC. Only its own secret crosses the boundary. */
export async function launchRecorder(options: { entry: string; home: string; data: string; secret: string; env: Environment }) {
  const { entry, home, data, secret, env } = options;
  const tools = await recorderTools(home, env);
  const directory = join(recorderHome(data), "sessions");
  await mkdir(directory, { recursive: true, mode: 0o700 });
  const childEnv: Environment = { ...tools, PORT: "0", HOST: "127.0.0.1", WORKSPACE_RECORDING_SECRET: secret, WORKSPACE_RECORDING_DIRECTORY: directory };
  for (const [key, value] of Object.entries(env)) {
    if (/^(PATH|HOME|SYSTEMROOT|WINDIR|TEMP|TMP|TMPDIR|LANG)$/i.test(key) ||
        /^WORKSPACE_RECORDING_(PORTS|SEGMENT_SECONDS|SESSIONS|TRACKS|RECEIVE_IP)$/.test(key)) childEnv[key] = value;
  }
  const child = fork(entry, [], { env: childEnv, execArgv: [], stdio: ["ignore", "ignore", "inherit", "ipc"] });
  try {
    const signal = AbortSignal.timeout(5000);
    const [port] = await Promise.race([once(child, "message", { signal }), once(child, "exit", { signal }).then(() => [])]);
    if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error("The recorder did not bind its local port.");
    return { child, env: { WORKSPACE_RECORDING_URL: "http://127.0.0.1:" + port, WORKSPACE_RECORDING_SECRET: secret } };
  } catch (error) {
    child.kill();
    throw error;
  }
}
