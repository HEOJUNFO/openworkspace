import { readFile, stat } from "node:fs/promises";
import { createReadStream } from "node:fs";
import { join } from "node:path";
import type { FastifyInstance } from "fastify";
import { DESKTOP_DOWNLOADS, DESKTOP_MANIFEST, DESKTOP_SIGNATURE, desktopManifest, desktopRoutes, type DesktopManifest, type DesktopRelease } from "@open-workspace/core/desktop";

/*
 * The desktop client a workspace gives out (DT9; decision 0138, item 9). A release of the server comes with the signed
 * description of the client that belongs to it, and a deployment without the internet puts the packages beside it. A
 * package that is not here is had where the project publishes it: the server itself fetches nothing. Whether a package
 * is what it says is the client's to check, by the signature.
 */

/** How long what was read stands, so that a release put in place shows without a restart. */
const FRESH_MS = 60_000;

export function desktopRelease(folder: string | undefined) {
  let read: { at: number; found: Promise<{ release: DesktopRelease; described: DesktopManifest } | undefined> } | undefined;
  async function look(from: string) {
    const manifest = await readFile(join(from, DESKTOP_MANIFEST), "utf8").catch(() => undefined);
    const described = manifest === undefined ? undefined : desktopManifest(manifest);
    if (manifest === undefined || !described) return undefined;
    const signature = (await readFile(join(from, DESKTOP_SIGNATURE), "utf8").catch(() => "")).trim();
    return { release: { manifest, ...(signature ? { signature } : {}) }, described };
  }
  const found = (now: number) => {
    if (!folder) return Promise.resolve(undefined);
    if (!read || now - read.at > FRESH_MS) read = { at: now, found: look(folder) };
    return read.found;
  };

  return {
    serve(app: FastifyInstance) {
      app.get(desktopRoutes.release, {
        schema: { summary: "The desktop client this workspace gives out", tags: ["server"], description: "The signed description of the client's packages, or 404 where this workspace gives none." },
      }, async (_request, reply) => {
        const here = await found(Date.now());
        reply.header("Cache-Control", "no-cache");
        return here ? reply.send(here.release) : reply.code(404).send({ code: "not_found", message: "This workspace gives out no desktop client." });
      });

      app.get<{ Params: { name: string } }>(`${desktopRoutes.packages}/:name`, {
        schema: {
          summary: "A package of the desktop client", tags: ["server"], description: "The package itself, or a redirect to where the project publishes it.",
          params: { type: "object", required: ["name"], properties: { name: { type: "string", maxLength: 128 } } },
        },
      }, async (request, reply) => {
        const here = await found(Date.now());
        // Only a name the manifest holds leads anywhere, so that no other file of the folder can be asked for.
        const named = here?.described.packages.find((entry) => entry.name === request.params.name);
        if (!here || !named) return reply.code(404).send({ code: "not_found", message: "There is no such package." });
        const path = join(folder!, named.name);
        const file = await stat(path).catch(() => undefined);
        if (!file?.isFile()) return reply.header("Cache-Control", "no-cache").redirect(`${DESKTOP_DOWNLOADS}/v${here.described.version}/${named.name}`, 302);
        return reply.header("Cache-Control", "no-cache").header("Content-Length", file.size).type("application/octet-stream")
          .header("Content-Disposition", `attachment; filename="${named.name}"`).send(createReadStream(path));
      });
    },
  };
}
