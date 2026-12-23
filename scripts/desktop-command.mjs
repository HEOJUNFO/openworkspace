/*
 * What the desktop client's `ows` (apps/desktop/command, in Rust) takes over from the command line of apps/cli as it
 * is: its help and the media types it names. `pnpm desktop:command` writes it after either changed, and
 * `pnpm check` compares.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { commandHelp, mediaTypes, usageOf } from "../apps/cli/src/cli.ts";

const place = fileURLToPath(new URL("../apps/desktop/command/src/shared.json", import.meta.url));
const shared = JSON.stringify({ usage: usageOf(true), help: commandHelp, mediaTypes }, null, 2) + "\n";

if (process.argv.includes("--check")) {
  if (readFileSync(place, "utf8") !== shared) {
    console.error("The desktop client's ows has older texts: run pnpm desktop:command");
    process.exit(1);
  }
} else writeFileSync(place, shared);
