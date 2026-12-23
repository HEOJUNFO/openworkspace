// Run on the checkout before pushing or use --staged to check the proposed commit.
import { execFileSync } from "node:child_process";
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { anchors, checkDecisions, checkLinks, checkPublication, prose } from "./docs-review.ts";

const root = fileURLToPath(new URL("..", import.meta.url));
const staged = process.argv.includes("--staged");
// Limit the diff itself to publication inputs. The generated licenses are
// managed separately by license:sync and must stay out of diagnostic output.
const reviewed = [
  "--", "*.md", "*.mdx", "*.txt", "*.ts", "*.tsx", "*.mts", "*.js", "*.jsx", "*.mjs", "*.cjs",
  "*.rs", "*.sql", "*.css", "*.html", "*.json", "*.jsonc", "*.toml", "*.yaml", "*.yml", "*.lock",
  "*.sh", "*.ps1", "*.wxs", "*.template", "*Dockerfile", "*.env.example", "*.npmrc",
  ":(exclude)platform/core/src/license.ts", ":(exclude)platform/server-core/src/license.ts",
];

function git(...args) {
  try {
    return execFileSync("git", args, { cwd: root, encoding: "utf8", stdio: "pipe", maxBuffer: 32 * 1024 * 1024 });
  } catch {
    // Git errors can include the captured patch or index contents.
    throw new Error("Publication check could not read git " + args[0] + " output.");
  }
}

function comparison() {
  if (staged) return "HEAD";
  if (process.env.PR_BASE_SHA) return process.env.PR_BASE_SHA;
  if (git("branch", "--remotes", "--list", "origin/main").trim()) {
    return git("merge-base", "origin/main", "HEAD").trim();
  }
  return "HEAD";
}

// Only report publication issues on added lines, including new files. Structural
// checks include unchanged files since a renamed section can break incoming links.
const base = comparison();
const previous = new Set(git("ls-tree", "-r", "--name-only", "-z", base).split("\0"));
const changes = new Map();
// With renames disabled, each raw record has one NUL-delimited path, in patch
// order. Patch headers can quote paths or append a tab to names with spaces.
// New files are checked in full below. Keep large new catalogs out of the buffered patch.
const [raw, patch = ""] = git("diff", "--diff-filter=a", "--raw", "-z", "--patch", "-U0", "--no-renames", "--no-color",
  "--no-ext-diff", "--no-textconv", ...(staged ? ["--cached"] : []), base, ...reviewed).split("\0\0");
const paths = raw.split("\0").filter((_, i) => i % 2 === 1);
let nextPath = 0;
let changed;
for (const line of patch.split("\n")) {
  if (line.startsWith("diff --git ")) {
    changed = new Set();
    changes.set(paths[nextPath++], changed);
  }
  const hunk = /^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@/.exec(line);
  if (hunk && changed) {
    const start = Number(hunk[1]);
    const count = Number(hunk[2] ?? 1);
    for (let line = start; line < start + count; line++) changed.add(line);
  }
}
if (nextPath !== paths.length) throw new Error("Cannot match publication patches to their paths.");

const docs = new Map();
const headings = new Map();
const errors = [];
function report(file, line, message, warning = false) {
  const location = `${file}:${line}: ${message}`;
  if (warning) console.warn(`Review ${location}`);
  else errors.push(location);
}

const unstaged = staged && new Set(git("diff", "--name-only", "-z", ...reviewed).split("\0"));
const files = git("ls-files", "-z", "--cached", ...(staged ? [] : ["--others", "--exclude-standard"]), ...reviewed);
for (const file of files.split("\0").filter(Boolean)) {
  const markdown = /\.mdx?$/i.test(file);
  const isNew = !previous.has(file);
  const added = changes.get(file);
  if (!markdown && !isNew && !added?.size) continue;
  const path = join(root, file);
  const fromIndex = unstaged && unstaged.has(file);
  if (!fromIndex && !lstatSync(path, { throwIfNoEntry: false })?.isFile()) continue;
  const text = fromIndex ? git("show", `:${file}`) : readFileSync(path, "utf8");
  if (isNew || added?.size) {
    checkPublication(text, (line) => isNew || added.has(line), report.bind(null, file));
  }
  if (!markdown) continue;
  const lines = prose(text);
  docs.set(file, lines);
  headings.set(file, anchors(lines));
}

// A local file left out of the proposed commit cannot satisfy a staged link.
const indexed = new Set();
if (staged) {
  for (const path of git("ls-files", "-z", "--cached").split("\0")) {
    indexed.add(path);
    for (let i = path.indexOf("/"); i !== -1; i = path.indexOf("/", i + 1)) indexed.add(path.slice(0, i));
  }
}
function exists(path) {
  if (/\.mdx?$/i.test(path)) return docs.has(path);
  if (!staged) return existsSync(join(root, path));
  return path === "." || indexed.has(path.replace(/\/$/, ""));
}
for (const [file, lines] of docs) checkLinks(file, lines, headings, exists, report.bind(null, file));
checkDecisions(docs, (file) => !previous.has(file), report);
if (errors.length) {
  console.error(errors.join("\n"));
  process.exitCode = 1;
} else {
  console.log(`Documentation checks passed (${docs.size} files).`);
}
