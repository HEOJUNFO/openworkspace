// Publish the qualified tarballs in dependency order. A failed job may resume after a partial release.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { engines, platforms, root } from "./engines.mjs";
import { readManifest } from "./workspace.mjs";

const registry = "https://registry.npmjs.org/";
const applications = ["@openworkspace.io/cli", "openworkspace.io"];
type Metadata = {
  versions: Record<string, { dist: { integrity: string } }>;
  "dist-tags": { latest?: string };
} | {
  time: { unpublished: { time: string; versions: string[] } };
};

async function lookup(name: string): Promise<Metadata | undefined> {
  const reply = await fetch(registry + name.replace("/", "%2f"), { signal: AbortSignal.timeout(30_000) });
  if (reply.status === 404) return;
  if (!reply.ok) throw new Error("Cannot check " + name + " on npm (HTTP " + reply.status + ").");
  return await reply.json() as Metadata;
}

// Only the stage placeholder, numbered betas and stable releases can hold the application tag.
function releaseNumber(version: string) {
  if (version === "0.0.0-stage") return [0, 0, 0, 0];
  const match = /^(\d+)\.(\d+)\.(\d+)(?:-beta\.([1-9]\d*))?$/u.exec(version);
  if (!match) throw new Error("Unexpected npm release version " + version);
  return [Number(match[1]), Number(match[2]), Number(match[3]), Number(match[4] ?? Infinity)];
}

export async function publishNpm(
  directory: string,
  ref: string,
  metadata: typeof lookup,
  publish: (args: string[]) => void,
  now: () => number = Date.now,
) {
  const { version } = readManifest(root, ".");
  if (ref !== "refs/tags/v" + version) throw new Error("Release tag does not match the workspace version.");
  const next = releaseNumber(version);
  const packages = engines().flatMap(engine => platforms.map(platform => ({
    name: engine.npmPrefix + "-" + platform, version: engine.version,
  })));
  for (const name of applications) packages.push({ name, version });

  // Check the entire set before the first write. Never publish an unrelated file from the release directory.
  const pending: string[] = [];
  for (const item of packages) {
    const { name, version: pin } = item;
    const file = join(directory, name.replace(/^@/, "").replace("/", "-") + "-" + pin + ".tgz");
    const manifest = JSON.parse(execFileSync("tar", ["-xOzf", file, "package/package.json"], { encoding: "utf8" }));
    if (manifest.private || manifest.name !== name || manifest.version !== pin) {
      throw new Error("Unexpected npm archive for " + name + "@" + pin);
    }
    const current = await metadata(name);
    // Rejecting the only staged upload can unpublish the placeholder. npm still returns HTTP 200.
    if (current && !("versions" in current)) {
      const removed = current.time?.unpublished;
      if (!removed || !Array.isArray(removed.versions) || !Number.isFinite(Date.parse(removed.time))) {
        throw new Error("Invalid npm metadata for " + name);
      }
      if (removed.versions.includes(pin)) throw new Error("Cannot reuse unpublished version " + name + "@" + pin);
      // https://docs.npmjs.com/policies/unpublish/
      const retryAt = Date.parse(removed.time) + 24 * 60 * 60 * 1000;
      if (now() < retryAt) throw new Error("Cannot publish " + name + " until " + new Date(retryAt).toISOString());
      pending.push(file);
      continue;
    }
    const existing = current?.versions[pin];
    // Native packages have independent versions and usually outlive several application releases.
    if (applications.includes(name)) {
      const latest = current?.["dist-tags"].latest;
      if (latest) {
        const previous = releaseNumber(latest);
        const index = next.findIndex((value, i) => value !== previous[i]);
        if (index >= 0 && next[index] < previous[index]) throw new Error("Refusing to move latest backwards for " + name);
      }
      if (existing && existing.dist.integrity !== "sha512-" + createHash("sha512").update(readFileSync(file)).digest("base64")) {
        throw new Error("Published contents differ for " + name + "@" + pin);
      }
    }
    if (!existing) pending.push(file);
  }
  for (const file of pending) {
    publish(["publish", file, "--ignore-scripts", "--registry", registry, "--access", "public", "--tag", "latest"]);
  }
}

if (import.meta.main) {
  const { GITHUB_REPOSITORY, GITHUB_EVENT_NAME, GITHUB_REF, NODE_AUTH_TOKEN } = process.env;
  if (GITHUB_REPOSITORY !== "dream-num/openworkspace" || GITHUB_EVENT_NAME !== "release" || !GITHUB_REF) {
    throw new Error("Only a product release can publish the npm packages.");
  }
  if (!NODE_AUTH_TOKEN) throw new Error("Configure NPM_TOKEN for npm publication.");
  await publishNpm(process.argv[2], GITHUB_REF, lookup, args => execFileSync("npm", args, { stdio: "inherit" }));
}
