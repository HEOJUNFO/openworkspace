import { writeFile } from "node:fs/promises";

// Run with node scripts/chat-emoji.ts when updating Unicode. See public/emoji/LICENSE.txt.
// The keyboard order and spellings come from UTS #51. CLDR supplies searchable names and synonyms.
const unicode = "https://www.unicode.org/Public/emoji/16.0/emoji-test.txt";
const cldr = "https://raw.githubusercontent.com/unicode-org/cldr-json/46.1.0/cldr-json";
async function download(url: string) {
  const result = await fetch(url);
  if (!result.ok) throw new Error(`${url}: ${result.status}`);
  return result.text();
}

type Annotations = Record<string, { tts: string[]; default: string[] }>;
async function annotations(language: string, derived = false): Promise<Annotations> {
  const kind = derived ? "annotationsDerived" : "annotations";
  const pack = derived ? "cldr-annotations-derived-full" : "cldr-annotations-full";
  const data = await download(`${cldr}/${pack}/${kind}/${language}/annotations.json`);
  return JSON.parse(data)[kind].annotations;
}

const groups: Record<string, string> = {
  "Smileys & Emotion": "faces", "People & Body": "people", "Animals & Nature": "nature",
  "Food & Drink": "food", "Travel & Places": "travel", Activities: "activities",
  Objects: "objects", Symbols: "symbols", Flags: "flags",
};
const en = await annotations("en");
const zh = { ...await annotations("zh"), ...await annotations("zh", true) };
const entries = new Map<string, { group: string; name: string }>();
let group = "";
for (const line of (await download(unicode)).split(/\r?\n/)) {
  if (line.startsWith("# group: ")) group = line.slice(9);
  const match = line.match(/; fully-qualified\s+# (\S+) E[\d.]+ (.+)$/);
  if (!match) continue;
  if (!groups[group]) throw new Error(`Unknown emoji group: ${group}`);
  entries.set(match[1], { group: groups[group], name: match[2] });
}

// Keep fixes for the pinned annotation release when refreshing the generated data.
const chineseNames: Record<string, string> = {
  "🦙": "美洲驼", "🐿": "花栗鼠", "🦕": "蜥脚类恐龙", "🦑": "鱿鱼", "🇨🇶": "旗: 萨克岛",
  "🦺": "反光安全背心", "🪮": "宽齿梳", "🪠": "马桶吸盘",
  "🥞": "松饼", "🌮": "墨西哥夹饼", "🌯": "墨西哥卷饼", "🍤": "炸虾",
};
const keepPreviousName = new Set(["🐿", "🦑", "🥞", "🌮", "🌯", "🍤"]);
const catalog: Record<string, string[][]> = {};
for (const [glyph, { group, name }] of entries) {
  if (/\p{Emoji_Modifier}/u.test(glyph)) continue;
  const key = glyph.replaceAll("\uFE0F", "");
  const chinese = chineseNames[key] ?? zh[key]?.tts[0] ?? name;
  const terms = new Set([...(en[key]?.default ?? []), ...(zh[key]?.default ?? [])]);
  if (keepPreviousName.has(key) && zh[key]) terms.add(zh[key].tts[0]);
  if (key === "🪮") terms.delete("夹子");
  const extra = [...terms].filter((term) => !name.includes(term) && !chinese.includes(term));
  const row = [glyph, name, chinese, extra.join(" ")];
  // Use only attested variants. In particular a skin tone can replace a presentation selector.
  const [first, ...rest] = [...glyph];
  const toned = first + "🏻" + rest.join("").replace(/^\uFE0F/, "");
  if (entries.has(toned) && [...toned].length <= 8) row.push(toned);
  (catalog[group] ??= []).push(row);
}

const sections = Object.entries(catalog).map(([id, rows]) =>
  `  "${id}": [\n    ${rows.map((row) => JSON.stringify(row)).join(",\n    ")}\n  ]`);
await writeFile(new URL("../modules/chat/client/emoji-data.json", import.meta.url), `{\n${sections.join(",\n")}\n}\n`);
