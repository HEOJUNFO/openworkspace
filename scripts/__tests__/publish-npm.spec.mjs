import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { test } from "node:test";
import { engines, platforms, root } from "../engines.mjs";
import { publishNpm } from "../publish-npm.ts";
import { readManifest } from "../workspace.mjs";

const { version } = readManifest(root, ".");
const ref = "refs/tags/v" + version;
const cli = "@openworkspace.io/cli";
const server = "openworkspace.io";

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), "npm-release-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  mkdirSync(join(dir, "package"));
  const archive = (name, pin = version, manifest = { name, version: pin }) => {
    const file = join(dir, name.replace(/^@/, "").replace("/", "-") + "-" + pin + ".tgz");
    writeFileSync(join(dir, "package/package.json"), JSON.stringify(manifest));
    execFileSync("tar", ["-czf", file, "-C", dir, "package"]);
    return file;
  };
  for (const engine of engines()) {
    for (const platform of platforms) archive(engine.npmPrefix + "-" + platform, engine.version);
  }
  const remote = archive(cli);
  const full = archive(server);
  const calls = [];
  const run = (lookup, tag = ref, now) => publishNpm(dir, tag, lookup, args => calls.push(args), now);
  return { archive, remote, full, calls, run };
}

test("a product release sends only the native bindings and the two qualified packages to npm in order", async t => {
  const { archive, remote, full, calls, run } = fixture(t);
  archive("@open-workspace/client");
  archive("@openworkspace.io/full");
  await run(name => name === server ? { versions: {}, "dist-tags": { latest: "0.0.0-stage" } } : undefined);
  assert.equal(calls.length, engines().length * platforms.length + 2);
  for (const [, file] of calls.slice(0, -2)) assert.match(basename(file), /^openworkspace\.io-engine-/);
  assert.deepEqual(calls.slice(-2).map(args => args[1]), [remote, full]);
  for (const [command, , ...args] of calls) {
    assert.equal(command, "publish");
    assert.deepEqual(args, ["--ignore-scripts", "--registry", "https://registry.npmjs.org/", "--access", "public", "--tag", "latest"]);
  }
});

test("a retry keeps existing engine versions and an identical CLI, but never replaces different contents", async t => {
  const { remote, full, calls, run } = fixture(t);
  const integrity = "sha512-" + createHash("sha512").update(readFileSync(remote)).digest("base64");
  const present = { dist: { integrity } };
  const versions = Object.fromEntries(engines().map(engine => [engine.version, present]));
  const existing = name => ({
    versions: name === cli ? { [version]: present } : versions,
    "dist-tags": { latest: version },
  });
  await run(name => name === server ? undefined : existing(name));
  assert.deepEqual(calls.map(args => args[1]), [full]);
  await assert.rejects(run(name => name === server ? existing(cli) : undefined), /contents differ/);
  assert.equal(calls.length, 1);
});

test("rejecting the only staged package leaves a registry record without versions for the next release", async t => {
  const { calls, full, run } = fixture(t);
  const time = "2026-12-22T17:51:54.203Z";
  const retry = Date.parse("2026-12-23T17:51:54.203Z");
  const lookup = versions => name => name === server ? { time: { unpublished: { time, versions } } } : undefined;
  const removed = lookup(["0.0.0-stage"]);
  await assert.rejects(run(removed, ref, () => retry - 1), /openworkspace\.io.*2026-12-23T17:51:54\.203Z/);
  await assert.rejects(run(lookup([version]), ref, () => retry), /cannot reuse/i);
  await assert.rejects(run(name => name === server ? {} : undefined), /Invalid npm metadata/);
  assert.deepEqual(calls, []);
  await run(removed, ref, () => retry);
  assert.equal(calls.at(-1)[1], full);
});

test("preflight rejects a wrong ref, rollback, registry failure or substituted final archive before any write", async t => {
  const { archive, calls, run } = fixture(t);
  await assert.rejects(run(() => undefined, "refs/heads/main"), /tag does not match/);
  await assert.rejects(run(name => name === server ? { versions: {}, "dist-tags": { latest: "99.0.0" } } : undefined), /backwards/);
  await assert.rejects(run(name => { if (name === server) throw new Error("offline"); }), /offline/);
  archive(server, version, { name: cli, version });
  await assert.rejects(run(() => undefined), /Unexpected npm archive/);
  assert.deepEqual(calls, []);
});
