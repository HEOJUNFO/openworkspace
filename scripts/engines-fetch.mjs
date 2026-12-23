// Installations without Cargo may use the matching release asset. Never load a partial download.
import { createHash, randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { chmod, mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { fetchNativeAsset } from "../apps/cli/src/native-download.ts";
import { asset, engineFilename, engineRelease, engines, hostPlatform, platforms, root } from "./engines.mjs";

const checksum = bytes => "sha256:" + createHash("sha256").update(bytes).digest("hex");

export async function fetchEngines({ optional, env = process.env, fetcher = fetch, base = root, platform = hostPlatform() }) {
  if (!platforms.includes(platform)) return;
  const offline = optional && (env.CI || env.npm_config_offline === "true");
  const cache = join(base, ".data/engines-cache");
  let tag, metadata;
  for (const engine of engines(base)) {
    if (engine.onDemand) continue;
    if (existsSync(join(base, engine.dir, engineFilename(engine, platform)))) continue;
    const require = createRequire(join(base, engine.dir, "package.json"));
    try { require.resolve(engine.npmPrefix + "-" + platform + "/package.json"); continue; } catch { /* Try the release cache. */ }
    const name = asset(engine, platform, base);
    const file = join(cache, name);
    const temporary = file + "." + randomUUID();
    try {
      // Existing loaders use the Cargo.lock suffix. Source-only changes must invalidate that cache too.
      const receipt = file + ".release";
      if (existsSync(file)) {
        tag ??= engineRelease(base);
        const saved = await readFile(receipt, "utf8").catch(() => "");
        if (saved === tag + " " + checksum(await readFile(file))) continue;
        await rm(file, { force: true });
        await rm(receipt, { force: true });
      }
      if (offline) continue;
      tag ??= engineRelease(base);
      const timeoutMs = optional ? 15_000 : 60_000;
      if (!metadata) {
        const signal = AbortSignal.timeout(timeoutMs);
        const release = await fetcher("https://api.github.com/repos/dream-num/openworkspace/releases/tags/" + tag, { signal });
        if (!release.ok) throw new Error("release unavailable");
        metadata = await release.json();
      }
      const entry = metadata.assets.find(value => value.name === name);
      if (!entry?.digest?.match(/^sha256:[0-9a-f]{64}$/)) throw new Error("matching verified binary unavailable");
      const response = await fetchNativeAsset(fetcher, entry.browser_download_url, timeoutMs);
      if (!response.ok) throw new Error("asset unavailable");
      const bytes = Buffer.from(await response.arrayBuffer());
      if (checksum(bytes) !== entry.digest) throw new Error("invalid checksum");
      await mkdir(cache, { recursive: true });
      await writeFile(temporary, bytes, { flag: "wx" });
      if (engine.kind === "binary" && process.platform !== "win32") await chmod(temporary, 0o755);
      await writeFile(receipt, tag + " " + entry.digest);
      await rename(temporary, file);
    } catch (error) {
      await rm(temporary, { force: true });
      if (!optional) throw error;
      console.warn("Optional " + engine.name + " engine unavailable. Using the built-in fallback.");
    }
  }
}

if (import.meta.main) await fetchEngines({ optional: process.argv.includes("--optional") });
