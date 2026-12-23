import assert from "node:assert/strict";
import { test } from "node:test";
import { activityRoleFilters, reportApps } from "@open-workspace/core/admin-reports";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { workspaceRoles } from "@open-workspace/core/organization";
import { argumentsOf, compareCatalogs, formatMessage, loadMessageRuntime } from "@open-workspace/intl/messages";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

test("Admin's Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // The others translate names whose English stays beside them in code: the app's and the console's own sections,
  // pages and services. Each module's display name and settings labels live in that module's own metadata and catalog.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^admin\.(app|section|admin|service)\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});

test("Admin localizes report labels and preserves model names, providers and commands in every language (GLB-021, BP16)", async () => {
  await loadMessageRuntime();
  const labels = [
    ...reportApps.map(app => "admin.reports.app." + app),
    ...[...activityRoleFilters, ...workspaceRoles, "person", "agent", "service", "system"].map(role => "admin.reports.role." + role),
  ];
  const identifiers = {
    "admin.ocr.benchmark": ["PaddleOCR", "Xeon 8350C", "OpenVINO"],
    "admin.ocr.reference": ["PP-OCRv6"],
    "admin.ocr.ready": ["Read"],
    "admin.reports.kindHint": ["drive.", "admin."],
    "admin.https.scope": ["Cloudflare", "DNS"],
    "admin.https.external": ["lego", "DNS", "TXT", "TCP"],
    "admin.https.downloadMacProfile": ["macOS", "iOS", ".mobileconfig"],
    "admin.https.downloadWinScript": ["Windows", ".ps1"],
    "admin.https.downloadLinuxCert": ["Linux", ".crt"],
  };
  for (const { tag } of interfaceLanguages) {
    const catalog: Record<string, string> = tag === "en-US" ? english : tag === "zh-CN" ? chinese : (await import(`./locales/${tag}.ts`)).default;
    for (const id of labels) assert.ok(catalog[id], tag + " " + id);
    for (const [id, tokens] of Object.entries(identifiers)) {
      for (const token of tokens) assert.ok(catalog[id].includes(token), tag + " " + id + " " + token);
    }
    const command = "ows https init --ip 192.168.x.x";
    assert.ok(formatMessage(tag, catalog["admin.https.lanNotEnrolled"], { command }).includes(command), tag);
    const publish = formatMessage(tag, catalog["admin.https.publishConfirm"], { domain: "work.example.org", port: "8443" });
    assert.ok(publish.includes("work.example.org") && publish.includes("8443"), tag);
  }
});
