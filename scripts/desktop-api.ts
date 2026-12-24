// Writes apps/desktop/api/schema: what the desktop client uses of the server's OpenAPI description, one file per
// module. The client's build makes its types from these files, so a capability that changes shows itself as a
// changed file here and as an error where the client reads it (apps/desktop/DESIGN.md, "Calls").
//
// `pnpm desktop:api` after adding an id to apps/desktop/api/used/<module>.txt or changing a capability in one;
// `pnpm desktop:api --check` says what is out of date and writes nothing, as `pnpm check` does.
import { mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const api = join(root, "apps/desktop/api");
type Schema = { [key: string]: unknown };
interface Described { paths: Record<string, { post?: { requestBody?: Content; responses?: Record<string, Content> } }> }
interface Content { content?: Record<string, { schema?: Schema }> }

/** The description of a server that keeps the accounts itself: one that signs people in elsewhere has no capabilities for passwords. */
export async function description(): Promise<Described> {
  const { compose } = await import("../apps/api/src/server.ts");
  const { readConfig } = await import("../platform/server-core/src/config.ts");
  const data = await mkdtemp(join(tmpdir(), "workspace-desktop-api-"));
  try {
    const server = await compose(readConfig({
      WORKSPACE_DATA: data, WORKSPACE_AUTH: "accounts", WORKSPACE_URL: "http://127.0.0.1:4999",
      WORKSPACE_WORKER: "off", WORKSPACE_EXCHANGE_UNIT_RUNTIME: "in-process",
    }));
    try {
      const response = await server.app.inject({ method: "GET", url: "/workspace-api/openapi.json" });
      if (response.statusCode !== 200) throw new Error(`The description answered HTTP ${response.statusCode}.`);
      return response.json();
    } finally { await server.close(); }
  } finally { await rm(data, { recursive: true, force: true }); }
}

/** What the types need of a schema: its shape. Words and limits stay with the server, which checks them. */
const KEPT = ["type", "required", "enum", "const", "nullable"];
function shape(schema: Schema | undefined): Schema {
  if (!schema || typeof schema !== "object") return {};
  const out: Schema = {};
  for (const key of KEPT) if (schema[key] !== undefined) out[key] = schema[key];
  // What an enumeration holds is the server's to extend; its type is all the client keeps.
  if (Array.isArray(out.enum)) { out.type ??= typeof out.enum[0]; delete out.enum; }
  if (out.const !== undefined) { out.type ??= typeof out.const; delete out.const; }
  if (schema.properties) out.properties = Object.fromEntries(Object.entries(schema.properties).map(([name, value]) => [name, shape(value as Schema)]));
  if (schema.items) out.items = shape(schema.items as Schema);
  if (schema.additionalProperties && typeof schema.additionalProperties === "object") out.additionalProperties = shape(schema.additionalProperties as Schema);
  for (const key of ["oneOf", "anyOf", "allOf"]) {
    if (Array.isArray(schema[key])) out[key] = (schema[key] as Schema[]).map(shape);
  }
  return out;
}

/**
 * What the client's list of capabilities asks for and this server has not, and with `check` each file that is out of
 * date; without it the files are written.
 */
export async function desktopApi(described: Described, check: boolean): Promise<string[]> {
  const problems: string[] = [];
  for (const file of (await readdir(join(api, "used"))).filter((name) => name.endsWith(".txt")).sort()) {
    const module = file.slice(0, -4);
    const ids = (await readFile(join(api, "used", file), "utf8")).split("\n").map((line) => line.replace(/#.*/, "").trim()).filter(Boolean);
    const capabilities = ids.flatMap((id) => {
      const route = described.paths[`/workspace-api/capabilities/${id}`]?.post;
      if (!route || !id.startsWith(`${module}.`) || ids.indexOf(id) !== ids.lastIndexOf(id)) {
        problems.push(`apps/desktop/api/used/${file}: ${id} is ${!route ? "no capability of this server" : id.startsWith(`${module}.`) ? "named twice" : "of another module"}`);
        return [];
      }
      return [{ id, input: shape(route.requestBody?.content?.["application/json"]?.schema), output: shape(route.responses?.["200"]?.content?.["application/json"]?.schema) }];
    });
    const text = `[\n${capabilities.map((capability) => JSON.stringify(capability)).join(",\n")}\n]\n`;
    const path = join(api, "schema", `${module}.json`);
    if (text === await readFile(path, "utf8").catch(() => "")) continue;
    if (check) problems.push(`apps/desktop/api/schema/${module}.json is not what the server describes: run pnpm desktop:api`);
    else { await writeFile(path, text); console.log(`schema/${module}.json: ${capabilities.length} capabilities`); }
  }
  return problems;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const given = process.argv.find((argument) => argument.endsWith(".json"));
  const described: Described = given ? JSON.parse(await readFile(given, "utf8")) : await description();
  const problems = await desktopApi(described, process.argv.includes("--check"));
  for (const problem of problems) console.error(problem);
  process.exit(problems.length ? 1 : 0);
}
