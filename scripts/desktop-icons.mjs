// Copies the icons the desktop client draws from Google Material Symbols into apps/desktop/ui/icons, by the names in
// names.txt there and in each app's apps/desktop/apps/<name>/icons.txt. The page's icons are scripts/icons.mjs. Run
// `node scripts/desktop-icons.mjs` after changing a list.
import { copyFileSync, existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const folder = fileURLToPath(new URL("../apps/desktop/ui/icons", import.meta.url));
const symbols = join(dirname(createRequire(import.meta.url).resolve("@material-symbols/svg-400/package.json")), "outlined");
const apps = fileURLToPath(new URL("../apps/desktop/apps", import.meta.url));
const lists = [join(folder, "names.txt"), ...readdirSync(apps).map((app) => join(apps, app, "icons.txt")).filter(existsSync)];
const read = (list) => readFileSync(list, "utf8").split("\n").map((line) => line.replace(/#.*/, "").trim()).filter(Boolean);
const names = [...new Set(lists.flatMap(read))];
const missing = names.filter((name) => !existsSync(join(symbols, `${name}.svg`)));
if (missing.length) { console.error(`Material Symbols has no ${missing.join(", ")}.`); process.exit(1); }
for (const file of readdirSync(folder)) if (file.endsWith(".svg") && !names.includes(file.slice(0, -4))) rmSync(join(folder, file));
for (const name of names) copyFileSync(join(symbols, `${name}.svg`), join(folder, `${name}.svg`));
console.log(`${names.length} icons`);
