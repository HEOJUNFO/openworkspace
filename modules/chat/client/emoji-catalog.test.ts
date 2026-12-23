import assert from "node:assert/strict";
import { test } from "node:test";
import { imageEmojiUrl } from "@open-workspace/chat-contracts";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { text } from "@open-workspace/intl/text";
import { emojiCatalog, findEmoji, imagePage, tones, withTone, type EmojiGroup } from "./emoji-catalog.ts";
import data from "./emoji-data.json" with { type: "json" };

test("CHAT-010, CHAT-012: every keyboard entry and tone is one glyph within Chat's reaction limit", () => {
  const glyphs = (Object.keys(data) as EmojiGroup[]).flatMap((group) => findEmoji(group, ""));
  assert.equal(glyphs.length, 1906);
  assert.equal(new Set(glyphs).size, glyphs.length);
  const variants = new Set(glyphs.flatMap((glyph) => tones.map((tone) => withTone(glyph, tone))));
  assert.equal(variants.size, 3486);
  for (const value of variants) {
    assert.equal(text.count(value), 1, value);
    assert.ok([...value].length <= 8, value);
  }
  assert.equal(withTone("👩‍💻", "🏾"), "👩🏾‍💻");
  assert.equal(withTone("✌️", "🏽"), "✌🏽");
  assert.equal(withTone("❤️", "🏿"), "❤️");
});

test("animated and 3D pages use unique, searchable artwork with stable message URLs", async () => {
  const { emojiName } = await emojiCatalog("zh-CN");
  for (const pack of ["anim", "3d"] as const) {
    const groups = (["faces", "gestures", "moods", "party"] as const).map(group => imagePage(pack, group));
    assert.ok(groups.every(group => group.length === 20));
    const all = groups.flat();
    assert.equal(new Set(all.map(imageEmojiUrl)).size, 80);
    assert.ok(all.every(token => imageEmojiUrl(token) && emojiName(token) !== token));
    assert.deepEqual(imagePage(pack, "featured"), groups.flatMap(group => group.slice(0, 5)));
  }
  assert.equal(imageEmojiUrl(":fluent_fire:"), imageEmojiUrl(":3d_fire:"));
  assert.equal(imageEmojiUrl(":blob_wave:"), imageEmojiUrl(":anim_wave:"));
  assert.equal(imageEmojiUrl(":anim_fire:"), undefined);
  assert.ok(findEmoji("featured", "火箭").includes(":3d_rocket:"));
  assert.ok(findEmoji("featured", "火箭").includes(":anim_blastoff:"));
});

test("emoji search crosses categories, ranks exact names first and accepts both languages", async () => {
  assert.equal(findEmoji("faces", " Rocket ")[0], "🚀");
  assert.equal(findEmoji("featured", "火箭")[0], "🚀");
  assert.ok(findEmoji("objects", "赞").includes("👍"));
  assert.ok(findEmoji("featured", "party popper").includes("🎉"));
  assert.equal(findEmoji("featured", "🏳️‍🌈")[0], "🏳️‍🌈");
  const zh = await emojiCatalog("zh-CN");
  assert.equal(zh.emojiName("🚀"), "火箭");
  assert.equal(zh.findEmoji("food", "墨西哥卷饼")[0], "🌯");
  assert.equal(zh.findEmoji("food", "墨西哥夹饼")[0], "🌮");
  assert.equal(zh.findEmoji("food", "炸虾")[0], "🍤");
  assert.equal(zh.findEmoji("food", "松饼")[0], "🥞");
  assert.equal(zh.emojiName("🦺"), "反光安全背心");
  assert.equal(zh.emojiName("🪮"), "宽齿梳");
  assert.equal(zh.emojiName("🪠"), "马桶吸盘");
  assert.equal(zh.emojiName("🦕"), "蜥脚类恐龙");
  assert.equal(zh.emojiName("🦑"), "鱿鱼");
  assert.ok(zh.findEmoji("nature", "乌贼").includes("🦑"));
  assert.equal(zh.emojiName("🦙"), "美洲驼");
  assert.equal(zh.emojiName("🐿️"), "花栗鼠");
  assert.ok(zh.findEmoji("nature", "松鼠").includes("🐿️"));
  assert.equal(zh.emojiName("🇨🇶"), "旗: 萨克岛");
  assert.deepEqual(findEmoji("flags", "zzzzzzzzzz"), []);
});

test("CHAT-010: every picker language searches localized names, flags and matching artwork", async () => {
  const named = Object.values(data).flat().map(([glyph]) => glyph).filter(glyph => !/^\p{Regional_Indicator}{2}$/u.test(glyph));
  for (const { tag } of interfaceLanguages) {
    const catalog = await emojiCatalog(tag);
    if (tag !== "en-US" && tag !== "zh-CN") {
      const labels = (await import(`./emoji-locales/${tag}.ts`)).default;
      assert.deepEqual(Object.keys(labels).sort(), [...named].sort(), tag);
      for (const glyph of named) {
        assert.ok(labels[glyph].trim(), tag + " " + glyph);
        assert.equal(catalog.emojiName(glyph), labels[glyph]);
      }
    }
    for (const [glyph] of data.flags) assert.notEqual(catalog.emojiName(glyph), glyph, tag + " " + glyph);
    const rocket = catalog.emojiName("🚀");
    assert.equal(catalog.emojiName(":3d_rocket:"), rocket);
    const results = catalog.findEmoji("featured", rocket);
    assert.equal(results[0], "🚀", tag);
    assert.ok(results.includes(":anim_blastoff:"), tag);
    assert.ok(catalog.findEmoji("people", catalog.emojiName("🇯🇵")).includes("🇯🇵"), tag);
    assert.equal(catalog.emojiName(":org_OpenAI:"), ":org_OpenAI:");
  }
  const de = await emojiCatalog("de");
  assert.equal(await emojiCatalog("de-DE"), de);
  assert.equal(de.findEmoji("featured", "Ha\u0308ndedruck")[0], "🤝");
  assert.equal(de.emojiName("🇯🇵"), "Japan");
  assert.equal(de.findEmoji("featured", "火箭")[0], "🚀");
});
