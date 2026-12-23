import { builtinModules } from "node:module";
import { existsSync } from "node:fs";
import { cp, mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve, sep } from "node:path";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { isCallExpression, isTemplateExpression, SyntaxKind } from "tsrs/ast";
import { ModuleKind, ScriptTarget } from "tsrs/proto";
import { API } from "tsrs/sync";
import { copyNpmDocuments, npmAppManifest, readManifest, workspacePackages } from "../../scripts/workspace.mjs";
import { engines, platforms } from "../../scripts/engines.mjs";
import { bundleUniver } from "./univer.mjs";
import { fullPackage } from "./bin/distribution.mjs";
import { interfaceLanguages } from "../../platform/core/src/localization.ts";
import { recorderRelease } from "../cli/src/recorder-build.ts";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const main = readManifest(root, ".");
const application = npmAppManifest(root, "apps/server");
const { values: { full } } = parseArgs({ options: { full: { type: "boolean" } } });
const output = join(here, full ? "dist-full" : "dist");
using compiler = new API({ cwd: root });
const temp = await mkdtemp(join(here, ".pack-"));
const internals = new Map();
// The QR encoder is loaded only by the installed enrollment command, outside the compiled API graph.
const dependencies = { uqr: main.dependencies.uqr };
const versions = new Map(Object.entries(main.dependencies));
const compiled = new Set();
const builtins = new Set(builtinModules);
const unix = path => path.split(sep).join("/");
const asJavaScript = path => path.replace(/\.ts$/, ".js");

for (const dir of workspacePackages(root)) {
  const part = readManifest(root, dir);
  for (const [name, version] of Object.entries(part.dependencies ?? {})) {
    if (!version.startsWith("workspace:")) versions.set(name, version);
  }
  for (const [key, target] of Object.entries(part.exports ?? {})) {
    if (typeof target !== "string") continue;
    internals.set(key === "." ? part.name : part.name + key.slice(1), resolve(root, dir, target));
  }
}

// Literal imports are listed on sourceFile.imports. Lazy catalog imports have a single
// variable filename instead. Follow only registered languages in the module's catalog folders.
function catalogImports(sourceFile) {
  const catalogs = [];
  function visit(node) {
    if (isCallExpression(node) && node.expression.kind === SyntaxKind.ImportKeyword) {
      const [specifier] = node.arguments;
      if (isTemplateExpression(specifier) && specifier.templateSpans.length === 1
        && specifier.templateSpans[0].literal.text === ".ts"
        && /^\.\.?\/(?:locales|starter-locales|starter-pack-locales|skill-templates)\/$/u.test(specifier.head.text)) {
        catalogs.push(specifier);
      }
    }
    node.forEachChild(visit);
  }
  visit(sourceFile);
  return catalogs;
}

async function compile(path) {
  if (compiled.has(path)) return;
  compiled.add(path);
  const destination = join(temp, "runtime", asJavaScript(relative(root, path)));
  await mkdir(dirname(destination), { recursive: true });
  if (/\.json$/u.test(path)) {
    await cp(path, destination);
    return;
  }
  const compilerOptions = { target: ScriptTarget.ES2022, module: ModuleKind.ESNext };
  let code = compiler.transpileModuleFromFile(path, { compilerOptions }).outputText;
  using parsed = compiler.createSourceFile(destination, code);
  const sourceFile = parsed.sourceFile;
  if (code.includes("import(`")) {
    for (const specifier of catalogImports(sourceFile)) {
      // Replacing the suffix in place preserves the offsets of the literal imports below.
      code = code.slice(0, specifier.end - 4) + ".js" + code.slice(specifier.end - 1);
      for (const { tag } of interfaceLanguages) {
        if (tag === "en-US" || tag === "zh-CN") continue; // Both are statically imported.
        await compile(resolve(dirname(path), specifier.head.text, tag + ".ts"));
      }
    }
  }
  // Follow emitted imports so type-only or client-only dependencies stay out of the server package.
  for (const imported of [...sourceFile.imports].reverse()) {
    const spec = imported.text;
    const target = spec.startsWith(".") ? resolve(dirname(path), spec) : internals.get(spec);
    if (!target) {
      if (builtins.has(spec) || spec.startsWith("node:")) continue;
      const name = spec.split("/").slice(0, spec.startsWith("@") ? 2 : 1).join("/");
      const version = versions.get(name);
      if (!version) throw new Error("Undeclared server import " + spec + " from " + relative(root, path));
      dependencies[name] = version;
      continue;
    }
    const next = unix(asJavaScript(relative(dirname(path), target)));
    const replacement = next.startsWith(".") ? next : "./" + next;
    code = code.slice(0, imported.getStart(sourceFile)) + JSON.stringify(replacement) + code.slice(imported.end);
    await compile(target);
  }
  await writeFile(destination, code);
}

try {
  for (const entry of ["apps/api/src/main.ts", "apps/api/src/first-administrator.ts", "apps/api/src/cluster-cli.ts", "apps/api/src/lan-https.ts", "apps/cli/src/main.ts", "apps/cli/src/installer.ts", "apps/cli/src/start-addresses.ts", "services/recorder/main.ts", "platform/server-core/src/tls/lan.ts"]) await compile(join(root, entry));
  // Exchange loads its native PDF binding at runtime when the PDF adapter is registered.
  if (dependencies["@univerjs-pro/exchange-node"]) {
    dependencies["@univerjs-pro/exchange-pdf-node-binding"] = versions.get("@univerjs-pro/exchange-pdf-node-binding");
  }
  const bundledDependencies = await bundleUniver(root, temp, dependencies);
  // The skills the server gives agents (X9) are kept beside each part's code: a package's own folder, or its module's
  // for a module's server side. Every one is copied, as the server reads them from where its code is.
  const skills = new Set();
  for (const dir of workspacePackages(root)) {
    for (const folder of [join(dir, "skills"), join(dirname(dir), "skills")]) if (existsSync(join(root, folder))) skills.add(unix(folder));
  }
  for (const asset of [...skills, "modules/automation/server/schema", "modules/office/cli-guides", "modules/office/server/manifest.txt"]) {
    await cp(join(root, asset), join(temp, "runtime", asset), { recursive: true });
  }
  await writeFile(join(temp, "runtime/package.json"), JSON.stringify({ type: "module", version: main.version, recorderRelease }) + "\n");
  await cp(join(here, "bin"), join(temp, "bin"), { recursive: true });
  await copyNpmDocuments(root, here, temp);
  if (full) {
    const guide = join(temp, "README.md");
    const source = await readFile(guide, "utf8");
    // Only rewrite npm commands. The website and the remote CLI keep their own names.
    await writeFile(guide, source.replaceAll(/(npm install -g |npx )openworkspace\.io\b/gu, "$1" + fullPackage));
    application.name = fullPackage;
  }
  await readFile(join(root, "dist/index.html"));
  await cp(join(root, "dist"), join(temp, "web"), { recursive: true, dereference: true });
  const optionalDependencies = {};
  for (const engine of engines()) {
    if (engine.onDemand) continue;
    for (const platform of platforms) optionalDependencies[engine.npmPrefix + "-" + platform] = engine.version;
  }
  const manifest = {
    ...application, optionalDependencies,
    bundledDependencies, dependencies: Object.fromEntries(Object.entries(dependencies).sort(([a], [b]) => a.localeCompare(b))),
  };
  await writeFile(join(temp, "package.json"), JSON.stringify(manifest, null, 2) + "\n");
  await rm(output, { recursive: true, force: true });
  await rename(temp, output);
  console.log("Server package prepared in " + relative(root, output));
} finally {
  await rm(temp, { recursive: true, force: true });
}
