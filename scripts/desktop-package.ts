/*
 * Packages of the desktop client (DT9; apps/desktop/DESIGN.md, "Packages and updates"). A package is made on the system
 * it is for: a disk image on macOS, an installer on Windows, a Debian package and an archive on Linux.
 *
 *   node scripts/desktop-package.ts [--version 1.2.3] [--out <folder>] [--built]   makes the packages for this computer
 *   node scripts/desktop-package.ts manifest <folder> [--version 1.2.3]            describes and signs what is in a folder
 *   node scripts/desktop-package.ts keys <file>                                    makes a key for one's own releases
 *
 * The signatures are the builder's, given by the environment. Without them a package works and is not trusted:
 *   OWS_RELEASE_KEY            the public key updates are checked with, instead of apps/desktop/release.pub
 *   OWS_RELEASE_SIGNING_KEY    the private key `manifest` signs with, as `keys` wrote it
 *   OWS_CODESIGN_IDENTITY      the Developer ID Application identity for codesign
 *   OWS_NOTARY_KEY, OWS_NOTARY_KEY_ID, OWS_NOTARY_ISSUER   the App Store Connect key for Apple's notary service
 *   OWS_WINDOWS_SIGN           a command that signs the file whose path follows it
 */
import { createHash, createPrivateKey, createPublicKey, generateKeyPairSync, sign } from "node:crypto";
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { DESKTOP_MANIFEST, DESKTOP_SCHEME, DESKTOP_SIGNATURE, desktopManifest, type DesktopArch, type DesktopManifest, type DesktopPackage, type DesktopPackageKind, type DesktopSystem } from "../platform/core/src/desktop.ts";
import { webrtc } from "./desktop-webrtc.ts";

const root = fileURLToPath(new URL("..", import.meta.url));
const client = join(root, "apps/desktop");
const PUBLIC_KEY = join(client, "release.pub");
const ID = "io.openworkspace.desktop";
const NAME = "Open Workspace";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { version: { type: "string" }, out: { type: "string" }, built: { type: "boolean" } } });
const version = (values.version ?? JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version as string).replace(/^v/, "");
const [command = "build", place] = positionals;

const run = (program: string, args: string[], options: { cwd?: string; env?: NodeJS.ProcessEnv } = {}) =>
  void execFileSync(program, args, { stdio: "inherit", cwd: root, ...options });

/** Ed25519 keys travel as their 32 bytes in base64: the client checks with nothing else. */
const publicOf = (key: ReturnType<typeof createPublicKey>) => Buffer.from(key.export({ format: "jwk" }).x!, "base64url").toString("base64");

function keys(file: string | undefined) {
  if (!file || existsSync(file)) throw new Error("Name a new file for the private key.");
  const pair = generateKeyPairSync("ed25519");
  writeFileSync(file, pair.privateKey.export({ format: "pem", type: "pkcs8" }), { mode: 0o600 });
  console.log(`The private key is in ${file}. Keep it where releases are signed, and nowhere else.\nThe public key, for apps/desktop/release.pub or OWS_RELEASE_KEY:\n${publicOf(pair.publicKey)}`);
}

function manifest(folder: string | undefined) {
  if (!folder) throw new Error("Name the folder that holds the packages.");
  const packages: DesktopPackage[] = [];
  for (const name of readdirSync(folder).sort()) {
    const parts = new RegExp(`^open-workspace-${version.replace(/[.+]/g, "\\$&")}-(macos|windows|linux)-(aarch64|x86_64)\\.(dmg|exe|deb|tar\\.gz)$`).exec(name);
    if (!parts) continue;
    const bytes = readFileSync(join(folder, name));
    packages.push({
      name, system: parts[1] as DesktopSystem, arch: parts[2] as DesktopArch, kind: parts[3] as DesktopPackageKind,
      size: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"),
    });
  }
  if (!packages.length) throw new Error(`There is no package of version ${version} in ${folder}.`);
  const described: DesktopManifest = { product: "open-workspace-desktop", version, packages };
  const text = `${JSON.stringify(described, null, 2)}\n`;
  if (!desktopManifest(text)) throw new Error("The manifest is not one the workspace would read.");
  writeFileSync(join(folder, DESKTOP_MANIFEST), text);
  rmSync(join(folder, DESKTOP_SIGNATURE), { force: true });
  const key = process.env.OWS_RELEASE_SIGNING_KEY;
  if (!key) return console.log(`${packages.length} packages are described. No OWS_RELEASE_SIGNING_KEY: no client takes them as an update.`);
  const signing = createPrivateKey(key);
  const expected = releaseKey();
  if (expected && expected !== publicOf(createPublicKey(signing))) throw new Error("The signing key does not belong to the public key the clients are built with.");
  writeFileSync(join(folder, DESKTOP_SIGNATURE), `${sign(null, Buffer.from(text), signing).toString("base64")}\n`);
  console.log(`${packages.length} packages are described and signed.`);
}

function releaseKey() {
  const given = process.env.OWS_RELEASE_KEY ?? (existsSync(PUBLIC_KEY) ? readFileSync(PUBLIC_KEY, "utf8") : "");
  const key = given.split("\n").filter((line) => !line.startsWith("#")).join("").trim();
  if (key && Buffer.from(key, "base64").length !== 32) throw new Error("The public key is not one of Ed25519.");
  return key || undefined;
}

async function build() {
  const system = ({ darwin: "macos", win32: "windows", linux: "linux" } as Record<string, DesktopSystem>)[process.platform];
  const arch: DesktopArch = process.arch === "arm64" ? "aarch64" : "x86_64";
  const out = resolve(values.out ?? join(client, "target/packages"));
  mkdirSync(out, { recursive: true });
  const target = resolve(process.env.CARGO_TARGET_DIR ?? join(client, "target"));
  const ending = system === "windows" ? ".exe" : "";
  const program = join(target, "release", `ows-desktop${ending}`), ows = join(target, "release", `ows${ending}`);
  const calls = await webrtc();
  if (!values.built) {
    const key = releaseKey();
    if (!key) console.log("There is no release key: this client takes no updates.");
    run("cargo", ["build", "--release", "--locked", "-p", "ows-desktop", "-p", "ows-command"], { cwd: client, env: { ...process.env, LK_CUSTOM_WEBRTC: calls, OWS_VERSION: version, ...(key ? { OWS_RELEASE_KEY: key } : {}) } });
  }
  const work = mkdtempSync(join(tmpdir(), "ows-package-"));
  const named = (kind: DesktopPackageKind) => join(out, `open-workspace-${version}-${system}-${arch}.${kind}`);
  try {
    if (system === "macos") macos(work, program, ows, calls, named("dmg"));
    else if (system === "windows") windows(work, program, ows, calls, named("exe"));
    else linux(work, program, ows, calls, arch, named);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
  for (const name of readdirSync(out).filter((name) => name.includes(`-${version}-${system}-${arch}.`))) console.log(`${join(out, name)}  ${(statSync(join(out, name)).size / 1024 ** 2).toFixed(1)} MB`);
}

/** The licenses: the workspace's own, and those of every library the programs are made of. */
function licenses(folder: string, calls: string) {
  mkdirSync(folder, { recursive: true });
  for (const file of ["LICENSE", "NOTICE"]) copyFileSync(join(root, file), join(folder, file));
  writeFileSync(join(folder, "THIRD-PARTY-LICENSES.txt"), [thirdParty(), ofCalls(calls)].join(`\n${"-".repeat(80)}\n\n`));
}

/** What the library for calls is made of, as it says itself. The linker leaves FFmpeg out of the program, so its text would be untrue here. */
function ofCalls(folder: string) {
  const parts = readFileSync(join(folder, "LICENSE.md"), "utf8").replace(/\r\n/g, "\n").split(/^(?=# )/m).filter((part) => part.startsWith("# ") && !part.startsWith("# ffmpeg\n"));
  if (!parts.some((part) => part.startsWith("# webrtc\n"))) throw new Error("The library for calls does not say what it is made of.");
  return parts.map((part) => part.replace(/^# (.+)$/m, "$1, part of WebRTC").replace(/^```$/gm, "").replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&#x27;", "'").replaceAll("&amp;", "&").trim()).join(`\n\n${"-".repeat(80)}\n\n`) + "\n";
}

/** What is linked for this system alone, each text once with the names of those that came with it. */
function thirdParty() {
  type Package = { id: string; name: string; version: string; license: string | null; repository: string | null; manifest_path: string; source: string | null };
  type Node = { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] };
  const host = /^host: (.+)$/m.exec(execFileSync("rustc", ["-vV"], { encoding: "utf8" }))![1];
  const read = execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", host], { cwd: client, encoding: "utf8", maxBuffer: 2 ** 28, stdio: ["ignore", "pipe", "ignore"] });
  const { packages, resolve } = JSON.parse(read) as { packages: Package[]; resolve: { nodes: Node[] } };
  const nodes = new Map(resolve.nodes.map((node) => [node.id, node]));
  const linked = new Set(packages.filter(({ name }) => name === "ows-desktop" || name === "ows-command").map(({ id }) => id));
  for (const id of linked) for (const { pkg, dep_kinds } of nodes.get(id)!.deps) if (dep_kinds.some(({ kind }) => kind === null)) linked.add(pkg);
  const texts = new Map<string, string[]>();
  for (const one of packages.filter(({ id, source }) => linked.has(id) && source)) {
    const folder = dirname(one.manifest_path);
    const files = readdirSync(folder).filter((name) => /^(licen[sc]e|copying|notice|unlicense)/i.test(name) && statSync(join(folder, name)).isFile());
    // Some publish only the name of their license. Its text is among the others, and the address says where they are.
    const found = files.length ? files.map((name) => readFileSync(join(folder, name), "utf8").replace(/\r\n/g, "\n").trim()) : [`Published under ${one.license ?? "the license"} of ${one.repository ?? one.name}.`];
    for (const text of found) texts.set(text, [...texts.get(text) ?? [], `${one.name} ${one.version} (${one.license ?? "see below"})`]);
  }
  return [...texts].map(([text, names]) => `${names.join("\n")}\n\n${text}\n`).join(`\n${"-".repeat(80)}\n\n`);
}

function macos(work: string, program: string, ows: string, calls: string, to: string) {
  const app = join(work, "image", `${NAME}.app`), contents = join(app, "Contents"), resources = join(contents, "Resources");
  for (const [from, folder, name] of [[program, "MacOS", "open-workspace"], [ows, "Helpers", "ows"]]) {
    mkdirSync(join(contents, folder), { recursive: true });
    copyFileSync(from, join(contents, folder, name));
  }
  licenses(resources, calls);
  copyFileSync(join(client, "app/icons/open-workspace.icns"), join(resources, "open-workspace.icns"));
  // What a version may hold is narrower on macOS: numbers alone.
  const numbers = version.replace(/[^0-9.].*$/, "");
  const words = { CFBundleDevelopmentRegion: "en", CFBundleDisplayName: NAME, CFBundleExecutable: "open-workspace", CFBundleIconFile: "open-workspace", CFBundleIdentifier: ID, CFBundleInfoDictionaryVersion: "6.0", CFBundleName: NAME, CFBundlePackageType: "APPL", CFBundleShortVersionString: numbers, CFBundleVersion: numbers, LSApplicationCategoryType: "public.app-category.productivity", LSMinimumSystemVersion: "13.0", ...purposes.en };
  const entries = Object.entries(words).map(([key, value]) => `\t<key>${key}</key>\n\t<string>${value}</string>\n`).join("");
  writeFileSync(join(contents, "Info.plist"), `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
${entries}	<key>CFBundleLocalizations</key>
	<array>
		<string>en</string>
		<string>zh-Hans</string>
	</array>
	<key>CFBundleURLTypes</key>
	<array>
		<dict>
			<key>CFBundleURLName</key>
			<string>${ID}</string>
			<key>CFBundleURLSchemes</key>
			<array>
				<string>${DESKTOP_SCHEME}</string>
			</array>
		</dict>
	</array>
	<key>CFBundleDocumentTypes</key>
	<array>
		<dict>
			<key>CFBundleTypeName</key>
			<string>${NAME} document</string>
			<key>CFBundleTypeRole</key>
			<string>Viewer</string>
			<key>LSHandlerRank</key>
			<string>Owner</string>
			<key>LSItemContentTypes</key>
			<array>
				<string>${ID}.document</string>
			</array>
		</dict>
	</array>
	<key>UTExportedTypeDeclarations</key>
	<array>
		<dict>
			<key>UTTypeIdentifier</key>
			<string>${ID}.document</string>
			<key>UTTypeDescription</key>
			<string>${NAME} document</string>
			<key>UTTypeConformsTo</key>
			<array>
				<string>public.data</string>
			</array>
			<key>UTTypeTagSpecification</key>
			<dict>
				<key>public.filename-extension</key>
				<array>
					<string>owlink</string>
				</array>
			</dict>
		</dict>
	</array>
	<key>NSHighResolutionCapable</key>
	<true/>
</dict>
</plist>
`);
  for (const [language, texts] of Object.entries(purposes)) {
    mkdirSync(join(resources, `${language}.lproj`));
    writeFileSync(join(resources, `${language}.lproj/InfoPlist.strings`), Object.entries(texts).map(([key, text]) => `"${key}" = "${text}";\n`).join(""));
  }
  const identity = process.env.OWS_CODESIGN_IDENTITY;
  // Without an identity the signature is the computer's own: Apple's chips run nothing that has none.
  const signing = (...more: string[]) => run("codesign", ["--force", "--options", "runtime", ...(identity ? ["--timestamp"] : []), "--sign", identity ?? "-", ...more]);
  signing("--identifier", `${ID}.ows`, join(contents, "Helpers/ows"));
  signing("--entitlements", join(client, "package/entitlements.plist"), app);
  run("codesign", ["--verify", "--strict", "--deep", app]);
  if (process.env.OWS_NOTARY_KEY) {
    const zip = join(work, "app.zip");
    run("ditto", ["-c", "-k", "--keepParent", app, zip]);
    notarize(zip);
    run("xcrun", ["stapler", "staple", app]);
  }
  symlinkSync("/Applications", join(work, "image/Applications"));
  rmSync(to, { force: true });
  run("hdiutil", ["create", "-quiet", "-volname", NAME, "-srcfolder", join(work, "image"), "-format", "ULMO", "-fs", "HFS+", to]);
  if (identity) run("codesign", ["--timestamp", "--sign", identity, to]);
  if (process.env.OWS_NOTARY_KEY) { notarize(to); run("xcrun", ["stapler", "staple", to]); }
}
/** Why macOS is asked for the microphone and the camera, in the words of its own question. */
const purposes: Record<"en" | "zh-Hans", Record<string, string>> = {
  en: { NSMicrophoneUsageDescription: "In calls and voice messages, others hear you.", NSCameraUsageDescription: "In calls, others see you." },
  "zh-Hans": { NSMicrophoneUsageDescription: "用于在通话和语音消息中让对方听到你。", NSCameraUsageDescription: "用于在通话中让对方看到你。" },
};
const notarize = (file: string) => run("xcrun", ["notarytool", "submit", file, "--wait", "--key", process.env.OWS_NOTARY_KEY!, "--key-id", process.env.OWS_NOTARY_KEY_ID!, "--issuer", process.env.OWS_NOTARY_ISSUER!]);

function windows(work: string, program: string, ows: string, calls: string, to: string) {
  const folder = join(work, "client"), exe = join(folder, `${NAME}.exe`);
  licenses(folder, calls);
  mkdirSync(join(folder, "command"));
  copyFileSync(program, exe);
  copyFileSync(ows, join(folder, "command/ows.exe"));
  writeFileSync(join(folder, "package"), "exe\n");
  const signs = (file: string) => {
    const [tool, ...args] = process.env.OWS_WINDOWS_SIGN?.split(" ") ?? [];
    if (tool) run(tool, [...args, file]);
  };
  signs(exe);
  signs(join(folder, "command/ows.exe"));
  const makensis = [process.env["ProgramFiles(x86)"], process.env.ProgramFiles].map((programs) => join(programs ?? "", "NSIS/makensis.exe")).find(existsSync) ?? "makensis";
  run(makensis, ["/V2", "/INPUTCHARSET", "UTF8", `/DFOLDER=${folder}`, `/DOUT=${to}`, `/DVERSION=${version}`, `/DICON=${join(client, "app/icons/open-workspace.ico")}`, join(client, "package/windows.nsi")]);
  signs(to);
}

function linux(work: string, program: string, ows: string, calls: string, arch: DesktopArch, named: (kind: DesktopPackageKind) => string) {
  const folder = join(work, "open-workspace");
  licenses(folder, calls);
  mkdirSync(join(folder, "command"));
  for (const [from, name] of [[program, "open-workspace"], [ows, "command/ows"]]) {
    copyFileSync(from, join(folder, name));
    chmodSync(join(folder, name), 0o755);
  }
  copyFileSync(join(client, "app/icons/256.png"), join(folder, "open-workspace.png"));
  for (const name of ["open-workspace.desktop", "open-workspace.xml"]) copyFileSync(join(client, "package", name), join(folder, name));
  // With everything it brings, so that an update never replaces a folder that holds more.
  writeFileSync(join(folder, "package"), ["tar.gz", ...readdirSync(folder), "package", ""].join("\n"));
  run("tar", ["--owner=0", "--group=0", "-czf", named("tar.gz"), "-C", work, "open-workspace"]);

  const deb = join(work, "deb"), to = join(deb, "opt/open-workspace");
  mkdirSync(join(deb, "opt"), { recursive: true });
  cpSync(folder, to, { recursive: true });
  writeFileSync(join(to, "package"), "deb\n");
  mkdirSync(join(deb, "usr/bin"), { recursive: true });
  symlinkSync("/opt/open-workspace/open-workspace", join(deb, "usr/bin/open-workspace"));
  mkdirSync(join(deb, "usr/share/applications"), { recursive: true });
  writeFileSync(join(deb, "usr/share/applications/open-workspace.desktop"), readFileSync(join(client, "package/open-workspace.desktop"), "utf8").replace("PROGRAM", "/opt/open-workspace/open-workspace"));
  mkdirSync(join(deb, "usr/share/mime/packages"), { recursive: true });
  copyFileSync(join(client, "package/open-workspace.xml"), join(deb, "usr/share/mime/packages/open-workspace.xml"));
  for (const size of [48, 128, 256, 512]) {
    const icons = join(deb, `usr/share/icons/hicolor/${size}x${size}/apps`);
    mkdirSync(icons, { recursive: true });
    copyFileSync(join(client, `app/icons/${size}.png`), join(icons, "open-workspace.png"));
  }
  // What it is linked to, named by the system it is built on, and what it opens while it runs.
  mkdirSync(join(work, "debian"));
  writeFileSync(join(work, "debian/control"), "Source: open-workspace\n\nPackage: open-workspace\nArchitecture: any\n");
  const linked = execFileSync("dpkg-shlibdeps", ["-O", join(to, "open-workspace"), join(to, "command/ows")], { cwd: work, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).replace(/^shlibs:Depends=/, "").trim();
  mkdirSync(join(deb, "DEBIAN"));
  writeFileSync(join(deb, "DEBIAN/control"), `Package: open-workspace
Version: ${version.replace("-", "~")}
Architecture: ${arch === "aarch64" ? "arm64" : "amd64"}
Maintainer: Open Workspace <https://github.com/dream-num/openworkspace>
Section: net
Priority: optional
Depends: ${linked}, libvulkan1, libwayland-client0, xdg-utils
Recommends: mesa-vulkan-drivers, gnome-keyring | kwalletmanager
Description: Your workspace: chat, mail, calendar, files and calls
 The desktop client of Open Workspace. It connects to the workspace of your organization.
`);
  run("dpkg-deb", ["--build", "--root-owner-group", "-Zxz", deb, named("deb")]);
}

if (command === "keys") keys(place);
else if (command === "manifest") manifest(place);
else if (command === "build") await build();
else throw new Error(`There is no command ${command}.`);
