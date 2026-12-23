import { emojiPacks, type ImageCategory, type ImagePack } from "@open-workspace/chat-contracts";
import { interfaceLanguageTag } from "@open-workspace/core/localization";
import data from "./emoji-data.json" with { type: "json" };

// The picker and inline suggestions share the index generated from scripts/chat-emoji.ts.
export type EmojiGroup = keyof typeof data;
export const tones = ["", "🏻", "🏼", "🏽", "🏾", "🏿"];
const entries = Object.entries(data).flatMap(([group, rows]) => rows.map(([glyph, en, zh, aliases, light]) => ({
  group, glyph, en, zh, light, terms: `${en} ${zh} ${aliases}`.toLowerCase(),
})));
const byGlyph = new Map(entries.map((entry) => [entry.glyph, entry]));

export function imagePage(pack: ImagePack, category: ImageCategory | "featured") {
  const groups = emojiPacks[pack];
  const names = category === "featured"
    ? Object.values(groups).flatMap(group => Object.keys(group).slice(0, 5))
    : Object.keys(groups[category]);
  return names.map(name => `:${pack}_${name}:`);
}

const images = new Map<string, string>();
for (const pack of ["anim", "3d"] as const) {
  const categories: Record<ImageCategory, Record<string, string>> = emojiPacks[pack];
  for (const group of Object.values(categories)) {
    for (const [name, glyph] of Object.entries(group)) images.set(`:${pack}_${name}:`, glyph);
  }
}

// Two regional indicators encode the region directly. Subdivision and other flags have their own names.
function region(glyph: string) {
  if (!/^\p{Regional_Indicator}{2}$/u.test(glyph)) return;
  return Array.from(glyph, part => String.fromCharCode(part.codePointAt(0)! - 0x1f1e6 + 65)).join("");
}

// Reopening a picker should not rebuild the index or look up every region again.
let cached: Awaited<ReturnType<typeof loadCatalog>> | undefined;

export async function emojiCatalog(requested: string) {
  const locale = interfaceLanguageTag(requested);
  if (cached?.locale === locale) return cached;
  const catalog = await loadCatalog(locale);
  cached = catalog;
  return catalog;
}

async function loadCatalog(locale: string) {
  const labels: Record<string, string> | undefined = locale === "en-US" || locale === "zh-CN"
    ? undefined : (await import(`./emoji-locales/${locale}.ts`)).default;
  const countries = labels && new Intl.DisplayNames(locale, { type: "region" });
  const names = new Map<string, string>();
  const search = new Map<string, string>();
  for (const { glyph, en, zh } of entries) {
    const code = countries && region(glyph);
    const name = code ? countries?.of(code) : labels?.[glyph];
    const label = name ?? (locale === "zh-CN" ? zh : en);
    names.set(glyph, label);
    search.set(glyph, label.normalize().toLowerCase());
  }
  return {
    locale, tones, imagePage, withTone,
    emojiName: (glyph: string) => names.get(images.get(glyph) ?? glyph) ?? glyph,
    findEmoji: (group: EmojiGroup | "featured", query: string) => findEmoji(group, query, search),
  };
}

export function withTone(glyph: string, tone: string) {
  const light = byGlyph.get(glyph)?.light;
  return light && tone ? light.replace("🏻", tone) : glyph;
}

export function findEmoji(group: EmojiGroup | "featured", query: string, search?: ReadonlyMap<string, string>): string[] {
  const needle = query.trim().normalize().toLowerCase();
  if (!needle) return entries.filter((entry) => entry.group === group).map((entry) => entry.glyph);
  const words = needle.split(/\s+/);
  const exact: string[] = [];
  const other: string[] = [];
  for (const { glyph, en, zh, terms } of entries) {
    const local = search?.get(glyph);
    if (local === needle || glyph === needle || en.toLowerCase() === needle || zh === needle) exact.push(glyph);
    else if (words.every((word) => local?.includes(word) || terms.includes(word))) other.push(glyph);
  }
  const matches = exact.concat(other);
  const selected = new Set(matches);
  const term = words.join("_");
  for (const [token, glyph] of images) {
    if (selected.has(glyph) || token.includes(term)) matches.push(token);
  }
  return matches;
}
