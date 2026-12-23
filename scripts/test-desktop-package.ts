/*
 * What a person does with a package of the desktop client, on the system it is for: installs it, starts it, uses the
 * command line that came with it, and takes an update (DAT-26). It is given two versions made by desktop-package.ts
 * and described with `manifest`, the older one first:
 *
 *   node scripts/test-desktop-package.ts <folder of the older> <folder of the newer>
 *
 * It installs into a folder of its own where the system lets it. On Windows and with a Debian package it changes the
 * computer it runs on, so that is for a workflow's machine: it wants CI=true there.
 */
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";
import { setTimeout as wait } from "node:timers/promises";
import { DESKTOP_MANIFEST, DESKTOP_SIGNATURE, desktopManifest, desktopRoutes, type DesktopPackageKind } from "../platform/core/src/desktop.ts";

const [older, newer] = process.argv.slice(2).map((folder) => {
  const text = readFileSync(join(folder, DESKTOP_MANIFEST), "utf8");
  return { folder, text, signature: readFileSync(join(folder, DESKTOP_SIGNATURE), "utf8").trim(), manifest: desktopManifest(text)! };
});
const system = { darwin: "macos", win32: "windows", linux: "linux" }[process.platform as "darwin" | "win32" | "linux"];
const arch = process.arch === "arm64" ? "aarch64" : "x86_64";
const package_ = (of: typeof older, kind: DesktopPackageKind) => {
  const found = of.manifest.packages.find((entry) => entry.system === system && entry.arch === arch && entry.kind === kind);
  assert.ok(found, `a ${kind} for ${system} on ${arch}`);
  return join(of.folder, found.name);
};
const work = mkdtempSync(join(process.env.RUNNER_TEMP ?? tmpdir(), "ows-installed-"));
const home = join(work, "home");
mkdirSync(home);

/** Runs a program to its end and answers what it said. The client gets a home of its own, and on Linux a screen. */
function run(program: string, args: string[], { fails = false, screen = false } = {}) {
  const [name, ...rest] = screen && system === "linux" ? ["xvfb-run", "-a", program, ...args] : [program, ...args];
  const env = system === "windows" ? process.env : { ...process.env, HOME: home, XDG_DATA_HOME: "", XDG_CONFIG_HOME: "" };
  const ended = spawnSync(name, rest, { encoding: "utf8", env, timeout: 180_000 });
  const said = `${ended.stdout ?? ""}${ended.stderr ?? ""}`;
  assert.equal(ended.status === 0, !fails, `${program} ${args.join(" ")}: ${ended.status} ${ended.error ?? ""}\n${said}`);
  return ended.stdout.trim();
}

/** A workspace that gives out a release, and packages that may have been altered on their way. */
let offered = newer, altered = false;
const server = createServer((request, response) => {
  if (request.url === desktopRoutes.release) return void response.end(JSON.stringify({ manifest: offered.text, signature: offered.signature }));
  const name = request.url?.split("/").pop() ?? "";
  if (!request.url?.startsWith(desktopRoutes.packages) || !existsSync(join(offered.folder, name))) return void response.writeHead(404).end();
  const bytes = readFileSync(join(offered.folder, name));
  if (altered) bytes[bytes.length >> 1] ^= 1;
  response.writeHead(200, { "content-length": bytes.length }).end(bytes);
}).listen(0, "127.0.0.1");
await new Promise((ready) => server.once("listening", ready));
const address = `http://127.0.0.1:${(server.address() as { port: number }).port}`;

/** The client is asked in another process while this one answers it. */
async function update(program: string, { fails = false } = {}) {
  const { spawn } = await import("node:child_process");
  const env = system === "windows" ? process.env : { ...process.env, HOME: home, XDG_DATA_HOME: "", XDG_CONFIG_HOME: "" };
  const child = spawn(program, ["--update", address], { env });
  let said = "";
  for (const stream of [child.stdout, child.stderr]) stream.on("data", (part) => said += part);
  const code = await new Promise((done) => child.once("close", done));
  assert.equal(code === 0, !fails, `the update: ${code}\n${said}`);
  return said;
}

/** Everything that holds for an installed client, whatever installed it. */
async function installed(program: string, command: string, replaces: boolean) {
  assert.equal(run(program, ["--version"]), older.manifest.version);
  run(program, ["--once"], { screen: true });
  console.log("It starts and draws its window.");
  const version = system === "windows" ? run("cmd", ["/d", "/c", command, "--version"]) : run(command, ["--version"]);
  assert.match(version, /^ows \d+\.\d+\.\d+/, "the command line answers");
  if (system !== "windows") {
    // The link the client puts where a terminal looks leads back to the package.
    run("ln", ["-s", command, join(home, "ows")]);
    assert.equal(run(join(home, "ows"), ["--version"]), version);
  }
  console.log(`The command line is there: ${version}`);

  if (!replaces) {
    await update(program, { fails: true });
    assert.equal(run(program, ["--version"]), older.manifest.version);
    return console.log("The package manager alone replaces it.");
  }
  altered = true;
  assert.match(await update(program, { fails: true }), /Altered/);
  assert.equal(run(program, ["--version"]), older.manifest.version);
  altered = false;
  console.log("An altered package is refused.");
  await update(program);
  for (let tries = 0; ; tries += 1) {
    const now = existsSync(program) ? spawnSync(program, ["--version"], { encoding: "utf8" }).stdout?.trim() : "";
    if (now === newer.manifest.version) break;
    assert.ok(tries < 120, `the new version is in its place, and not ${now}`);
    await wait(500);
  }
  // The installer has started the new client.
  if (system === "windows") { await wait(3000); spawnSync("taskkill", ["/F", "/IM", "Open Workspace.exe"]); }
  run(program, ["--once"], { screen: true });
  assert.match(await update(program), /up to date/);
  offered = older;
  assert.match(await update(program), /up to date/);
  offered = newer;
  console.log(`It updated itself from ${older.manifest.version} to ${newer.manifest.version}, and not back.`);
}

try {
  if (system === "macos") {
    const image = join(work, "image"), app = join(work, "Open Workspace.app");
    run("hdiutil", ["attach", "-quiet", "-nobrowse", "-readonly", "-mountpoint", image, package_(older, "dmg")]);
    try { run("ditto", [join(image, "Open Workspace.app"), app]); } finally { run("hdiutil", ["detach", "-quiet", "-force", image]); }
    run("codesign", ["--verify", "--strict", "--deep", app]);
    await installed(join(app, "Contents/MacOS/open-workspace"), join(app, "Contents/Resources/command/ows"), true);
    run("codesign", ["--verify", "--strict", "--deep", app]);
  } else if (system === "windows") {
    assert.ok(process.env.CI, "this installs a program on the computer");
    run(package_(older, "exe"), ["/S"]);
    const folder = join(process.env.LOCALAPPDATA!, "Programs/Open Workspace"), program = join(folder, "Open Workspace.exe");
    const opens = run("reg", ["query", "HKCU\\Software\\Classes\\open-workspace\\shell\\open\\command", "/ve"]);
    assert.ok(opens.includes(program.replaceAll("/", "\\")), opens);
    await installed(program, join(folder, "command/ows.cmd"), true);
    run(join(folder, "Uninstall.exe"), ["/S"]);
    for (let tries = 0; existsSync(program); tries += 1) { assert.ok(tries < 60, "it is taken away"); await wait(500); }
    run("reg", ["query", "HKCU\\Software\\Classes\\open-workspace"], { fails: true });
  } else {
    run("tar", ["-xzf", package_(older, "tar.gz"), "-C", work]);
    const folder = join(work, "open-workspace");
    await installed(join(folder, "open-workspace"), join(folder, "command/ows"), true);
    assert.match(readFileSync(join(home, ".local/share/applications/open-workspace.desktop"), "utf8"), /MimeType=x-scheme-handler\/open-workspace;/);
    assert.equal(run("xdg-mime", ["query", "default", "x-scheme-handler/open-workspace"]), "open-workspace.desktop");
    rmSync(join(home, "ows"));
    if (process.env.CI) {
      run("sudo", ["apt-get", "install", "-y", package_(older, "deb")]);
      await installed("/usr/bin/open-workspace", "/opt/open-workspace/command/ows", false);
      run("sudo", ["apt-get", "remove", "-y", "open-workspace"]);
      assert.ok(!existsSync("/opt/open-workspace"), "it is taken away");
    }
  }
  console.log("Every step passed.");
} finally {
  server.close();
  rmSync(work, { recursive: true, force: true });
}
