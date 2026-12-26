import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { lifted, soften, tones } from "./own.ts";

const plain = (...shades: number[]) => Uint8ClampedArray.from(shades.flatMap(shade => [shade, shade, shade, 255]));
/** The light on a surface of this encoded brightness, and the contrast of two. */
const light = (shade: number) => shade <= .04045 ? shade / 12.92 : ((shade + .055) / 1.055) ** 2.4;
const contrast = (one: number, other: number) => (Math.max(light(one), light(other)) + .05) / (Math.min(light(one), light(other)) + .05);

test("a bright picture is veiled more on a dark page than a dark one", () => {
  const [night, day, snow] = [plain(10, 30, 60), plain(90, 130, 170), plain(235, 245, 255)].map(tones);
  assert.ok(night.dark < day.dark && day.dark < snow.dark);
  for (const { dark, card } of [night, day, snow]) assert.ok(dark >= .35 && dark <= .78 && card >= .62 && card <= .82, "the picture is still seen");
});

test("words on a glass card stay readable over black, over white and over both", () => {
  // The accent of the default interface, the faintest color of words on a card, is as bright as this gray.
  const accent = 95 / 255;
  for (const shades of [[0], [255], [0, 255], [0, 0, 0, 255], [128]]) {
    const { card } = tones(plain(...shades));
    const behind = Math.min(...shades) / 255;
    assert.ok(contrast(accent, card + (1 - card) * lifted(behind)) >= 4.5, shades.join());
  }
});

test("the glass lifts the picture as the style sheet does", () => {
  const [, contrast, brightness] = /\.wd-glass > img \{[^}]*contrast\(([\d.]+)\) brightness\(([\d.]+)\)/.exec(readFileSync(new URL("desk.css", import.meta.url), "utf8"))!.map(Number);
  for (const luma of [0, .3, 1]) assert.ok(Math.abs(lifted(luma) - ((luma - .5) * contrast + .5) * brightness) < 1e-9);
});

test("blurring keeps an even picture and its transparency, and evens out an edge", () => {
  assert.deepEqual([...soften(plain(...Array(48).fill(90)), 8, 6)], [...plain(...Array(48).fill(90))]);
  const edge = soften(plain(...Array.from({ length: 64 }, (_, at) => at % 16 < 8 ? 0 : 255)), 16, 4, 2);
  const row = Array.from({ length: 16 }, (_, x) => edge[x * 4]);
  assert.deepEqual(row, [...row].sort((left, right) => left - right), "it rises without a step back");
  assert.ok(row[7] > 60 && row[8] < 195 && row[0] === 0 && row[15] === 255);
  assert.ok(Array.from({ length: 64 }, (_, at) => edge[at * 4 + 3]).every(alpha => alpha === 255));
});
