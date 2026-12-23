import assert from "node:assert/strict";
import { test } from "node:test";
import type { ExecutionContext } from "@open-workspace/core/context";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { dashboards, dashboardScript, sampleRows } from "@open-workspace/sites-contracts";
import { drafts } from "./drafts.ts";
import { memorySites } from "./memory.ts";
import { starterPreview } from "./starter-preview.ts";
import { starterWords } from "./starter-catalog.ts";
import { templateFiles, templateIds } from "./templates.ts";

const localized = new Set(["blank", "event", "club", "project", "team", "help-center"]);

test("every gallery starter has a self-contained example only while its files match the original", async () => {
  const store = drafts({ repository: memorySites() });
  const caller: ExecutionContext = {
    workspace: "workspace", actor: { id: "pat", name: "Pat", kind: "person" }, channel: "page", requestId: "site", scopes: ["read", "write"],
  };
  const name = "A & B </title><script>changed()</script>";
  for (const id of templateIds.filter(id => !localized.has(id) || id === "blank")) {
    const { files } = templateFiles(id, name, "zh-CN");
    const saved = await store.prepare(caller, { files });
    const version = saved.map(entry => entry.file);
    const example = starterPreview(id, name, version);
    assert.ok(example, id);
    assert.match(example, /default-src 'none'/);
    assert.doesNotMatch(example, /<script>changed\(\)|<script src=|href="style.css"|href="#|src="\w+\.webp"|url\(\w+\.webp\)|window\.workspace/);
    for (const file of version) {
      const changed = version.map(entry => entry === file ? { ...entry, hash: "changed" } : entry);
      assert.equal(starterPreview(id, name, changed), undefined, file.path);
    }
  }
});

test("each language seeds complete gallery pages without changing titles, file paths or binding names", () => {
  for (const id of templateIds) {
    const english = templateFiles(id, "A & B");
    assert.deepEqual(templateFiles(id, "A & B", '"><script>'), english);
    for (const { tag, direction } of interfaceLanguages) {
      const { files, navigation } = templateFiles(id, "A & B", tag);
      assert.deepEqual(files.map(file => file.path), english.files.map(file => file.path));
      assert.deepEqual(navigation.map(entry => entry.target), english.navigation.map(entry => entry.target));
      const page = files[0].content!;
      const lang = tag === "en-US" ? "en" : tag;
      assert.ok(page.includes(`<html lang="${lang}"${direction === "rtl" ? ' dir="rtl"' : ""}>`));
      assert.match(page, /<title>A &amp; B<\/title>/);
      assert.doesNotMatch(page, /undefined/);
      if (tag !== "en-US") assert.notEqual(page.split("<body>")[1], english.files[0].content!.split("<body>")[1], `${tag} ${id}`);
      const dashboard = dashboards.find(key => key === id);
      if (dashboard) {
        const script = files.find(file => file.path === dashboardScript(dashboard))!.content!;
        assert.ok(script.includes(JSON.stringify(sampleRows(dashboard, tag))));
        assert.ok(script.includes(`"id":"${id}"`));
      }
    }
  }
});

test("a saved dashboard preview keeps its original language and never runs modified scripts", async () => {
  const store = drafts({ repository: memorySites() });
  const caller: ExecutionContext = {
    workspace: "workspace", actor: { id: "pat", name: "Pat", kind: "person" }, channel: "page", requestId: "site", scopes: ["read", "write"],
  };
  for (const { tag } of interfaceLanguages) {
    const { files } = templateFiles("growth", "A & B", tag);
    const version = (await store.prepare(caller, { files })).map(entry => entry.file);
    const preview = starterPreview("growth", "A & B", version);
    assert.ok(preview, tag);
    assert.ok(preview.includes(starterWords(tag).starter.dashboard.growth), tag);
    assert.ok(preview.includes(JSON.stringify(sampleRows("growth", tag))));
    assert.doesNotMatch(preview, /window\.workspace/);
    const changed = version.map(file => file.path === dashboardScript("growth") ? { ...file, hash: "changed" } : file);
    assert.equal(starterPreview("growth", "A & B", changed), undefined);
  }
});

test("localized site starters keep page paths and translate navigation and page text", () => {
  for (const id of templateIds.filter(id => localized.has(id))) {
    const english = templateFiles(id, "A & B");
    const draft = templateFiles(id, "A & B", "zh-CN");
    assert.deepEqual(draft.files.map(file => file.path), english.files.map(file => file.path));
    assert.deepEqual(draft.navigation.map(item => item.target), english.navigation.map(item => item.target));
    for (const item of draft.navigation) assert.match(item.label, /\p{Script=Han}/u);
    for (const file of draft.files.filter(file => file.path.endsWith(".html"))) {
      assert.match(file.content!, /<html lang="zh-CN">/);
      assert.match(file.content!, /<title>.*A &amp; B<\/title>/);
      assert.match(file.content!, /<h1>\p{Script=Han}/u);
      assert.doesNotMatch(file.content!.split("<body>")[1], />[a-zA-Z]/);
    }
    assert.deepEqual(templateFiles(id, "A & B", "en-US"), english);
  }
});

test("only the server's original starter photos can enter a Site without a Drive reference", async () => {
  const store = drafts({ repository: memorySites() });
  const caller: ExecutionContext = {
    workspace: "workspace", actor: { id: "pat", name: "Pat", kind: "person" }, channel: "page", requestId: "site", scopes: ["read", "write"],
  };
  const { files } = templateFiles("hub", "Company");
  const photo = files.find(file => file.path === "studio.webp")!;
  await assert.rejects(store.prepare(caller, { files: [{ ...photo }] }), /Upload media to Drive/);
  const limits = { bytes: 1024 * 1024, files: 5 };
  const draft = await store.change(caller, "team", 0, { files }, limits);
  const original = await store.read(caller.workspace, draft.files, photo.path);
  assert.equal(original?.bytes.toString("base64"), photo.content);
  assert.equal(original?.file.type, "image/webp");
  await assert.rejects(store.change(caller, "team", 1, { put: [photo] }, { ...limits, bytes: 1 }), /larger|limit|bytes/i);
});
