// Draws the desktop client's own icon from the workspace's mark, public/favicon.svg, into apps/desktop/app/icons: an
// .icns for macOS, with the margin and corners its applications have, an .ico for Windows and pictures for Linux.
// Run `node scripts/desktop-app-icon.mjs` after changing the mark. It draws with the installed Chrome.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";

const to = fileURLToPath(new URL("../apps/desktop/app/icons/", import.meta.url));
const mark = `data:image/svg+xml;base64,${readFileSync(new URL("../public/favicon.svg", import.meta.url)).toString("base64")}`;
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ viewport: { width: 1024, height: 1024 } });

/** The mark on a white tile. macOS draws its tile 824 of 1024 wide with a shadow below; elsewhere it fills the picture. */
async function draw(size, tile) {
  await page.setViewportSize({ width: size, height: size });
  const of = (share) => `${size * share}px`;
  await page.setContent(`<style>
    body { margin: 0; background: transparent; }
    div { position: absolute; inset: ${of((1 - tile) / 2)}; display: grid; place-items: center; background: #fff;
      border-radius: ${of(tile * 0.2246)}; box-shadow: ${tile < 1 ? `0 ${of(0.01)} ${of(0.02)} rgb(0 0 0 / .3)` : `inset 0 0 0 ${of(1 / 128)} rgb(0 0 0 / .08)`}; }
    img { width: 72%; height: 72%; }
  </style><div><img src="${mark}"></div>`);
  // Decoded, and drawn: a picture taken in the frame before has the tile alone.
  await page.locator("img").evaluate(async (img) => { await img.decode(); await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))); });
  return page.screenshot({ omitBackground: true });
}

mkdirSync(to, { recursive: true });
const parts = [];
for (const [type, size] of [["icp4", 16], ["icp5", 32], ["ic07", 128], ["ic08", 256], ["ic09", 512], ["ic10", 1024], ["ic11", 32], ["ic12", 64], ["ic13", 256], ["ic14", 512]]) {
  const picture = await draw(size, 824 / 1024), head = Buffer.alloc(8);
  head.write(type, 0, "ascii"); head.writeUInt32BE(picture.length + 8, 4);
  parts.push(head, picture);
}
const length = Buffer.alloc(8);
length.write("icns", 0, "ascii"); length.writeUInt32BE(parts.reduce((sum, part) => sum + part.length, 8), 4);
writeFileSync(`${to}open-workspace.icns`, Buffer.concat([length, ...parts]));

const sizes = [16, 24, 32, 48, 64, 256], pictures = [];
for (const size of sizes) pictures.push(await draw(size, 1));
const head = Buffer.alloc(6 + 16 * sizes.length);
head.writeUInt16LE(1, 2); head.writeUInt16LE(sizes.length, 4);
let at = head.length;
sizes.forEach((size, index) => {
  const entry = 6 + 16 * index;
  head[entry] = head[entry + 1] = size % 256;
  head.writeUInt16LE(1, entry + 4); head.writeUInt16LE(32, entry + 6);
  head.writeUInt32LE(pictures[index].length, entry + 8); head.writeUInt32LE(at, entry + 12);
  at += pictures[index].length;
});
writeFileSync(`${to}open-workspace.ico`, Buffer.concat([head, ...pictures]));
for (const size of [48, 128, 256, 512]) writeFileSync(`${to}${size}.png`, await draw(size, 1));
await browser.close();
console.log(`The icon is drawn in ${to}`);
