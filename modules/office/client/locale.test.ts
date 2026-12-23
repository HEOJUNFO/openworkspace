import assert from "node:assert/strict";
import { test } from "node:test";
import { LocaleType } from "@univerjs/core";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { packLanguage, univerLocale } from "./commands.ts";
import { directionOf, univerRegion } from "./locale.ts";

/* The format region reaches Univer as the nearest `region` it has, by language and script, then region (G6). */
test("a format region becomes the nearest Univer region, never across scripts", () => {
  assert.equal(univerRegion("de-DE"), LocaleType.DE_DE);
  assert.equal(univerRegion("en-GB"), LocaleType.EN_US);
  assert.equal(univerRegion("de-AT"), LocaleType.DE_DE);
  assert.equal(univerRegion("pt-PT"), LocaleType.PT_BR);
  // Hong Kong writes Traditional Chinese: it is zh-HK, and Singapore's Simplified Chinese is zh-CN, never zh-TW.
  assert.equal(univerRegion("zh-HK"), LocaleType.ZH_HK);
  assert.equal(univerRegion("zh-SG"), LocaleType.ZH_CN);
  assert.equal(univerRegion("sw-KE"), undefined);
  assert.equal(univerRegion("not a tag"), undefined);
});

test("Univer's interface turns with the interface language", () => {
  assert.equal(directionOf("ar-SA"), "rtl");
  assert.equal(directionOf("zh-CN"), "ltr");
});

test("all declared interface languages have a matching Univer locale", () => {
  const tags = interfaceLanguages.map(({ tag }) => tag);
  assert.deepEqual(tags.sort(), Object.values(LocaleType).sort());
  for (const tag of tags) {
    assert.equal(packLanguage(tag), tag);
    assert.equal(univerLocale(tag), tag);
  }
  assert.equal(directionOf("fa-IR"), "rtl");
  assert.equal(univerLocale("und"), LocaleType.EN_US);
});

test("the image picker title is available before Office menus load and stays the same afterwards", async () => {
  const key = "office.menu.insert.image.drive";
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US") continue;
    const { default: messages } = tag === "zh-CN" ? await import("./messages.zh-CN.ts") : await import(`./locales/${tag}.ts`);
    const { default: menus } = tag === "zh-CN" ? await import("./menus.zh-CN.ts") : await import(`./menus/locales/${tag}.ts`);
    assert.ok(messages[key]?.trim(), tag);
    assert.equal(messages[key], menus[key], tag);
  }
});

test("local document controls cover the SDK's labels and preserve parameter references", async () => {
  const { default: english } = await import("@univerjs-pro/docs-sdt-ui/locale/en-US");
  function labels(value: unknown, path = ""): Record<string, string[]> {
    if (typeof value === "string") {
      assert.ok(value.trim(), path);
      return { [path]: (value.match(/\{[^{}]+\}/g) ?? []).sort() };
    }
    assert.ok(value && typeof value === "object", path);
    return Object.assign({}, ...Object.entries(value).map(([key, node]) => labels(node, path + "." + key)));
  }
  for (const locale of ["zh-HK", "de-DE", "it-IT", "pt-BR", "pl-PL", "id-ID", "ar-SA"]) {
    const { default: pack } = await import(`./sdt-locales/${locale}.ts`);
    assert.deepEqual(labels(pack), labels(english), locale);
  }
});
