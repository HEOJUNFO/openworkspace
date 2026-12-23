import { expect, test, type APIRequestContext } from "@playwright/test";
import type { RestoreReport } from "../platform/core/src/operations";
import { preferences, resetPreferences, setLanguage } from "./support/localization";
import { openAdminPage } from "./support/admin";
import { SERVER, startEmpty } from "./support/workspace";

/*
 * Operations the customer's IT runs alone, in Admin (EN3; ENT-042, ENT-043, ENT-045). The person of a workspace of one's
 * own administers both the organization and the deployment. The end-to-end server is never restored and writes no
 * journal, so Backup and restore shows both as they are then, with what to do; a restore held and released is tested
 * through the server on both databases (apps/api/src/operations.test.ts), as the backup and restore commands are
 * (apps/cli/src/operations.test.ts).
 */

test.beforeEach(startEmpty);

async function upload(request: APIRequestContext, name: string, text: string) {
  const made = await request.post(`${SERVER}/workspace-api/files`, { data: { kind: "upload", name, parentId: null, mediaType: "text/plain", size: Buffer.byteLength(text) } });
  expect(made.ok(), await made.text()).toBeTruthy();
  const { id } = await made.json() as { id: string };
  const stored = await request.put(`${SERVER}/workspace-api/files/${id}/bytes`, { data: Buffer.from(text), headers: { "content-type": "application/octet-stream" } });
  expect(stored.ok(), await stored.text()).toBeTruthy();
  return id;
}

test("Backup and restore says the deployment was never restored, how to back it up, and that it writes no journal (ENT-042, ENT-043)", async ({ page }) => {
  await page.goto("/#/admin");
  await openAdminPage(page, "Reporting", "Backup and restore");
  await expect(page.getByRole("heading", { name: "Backup and restore", exact: true, level: 1 })).toBeVisible();
  await expect(page.getByText("This deployment was never restored from a backup.")).toBeVisible();
  await expect(page.getByText("ows backup --to /backups/nightly --key-file /etc/workspace/backup.key")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Journal of revocations", level: 2 })).toBeVisible();
  await expect(page.getByText(/This deployment writes no journal \(WORKSPACE_JOURNAL\)/)).toBeVisible();
  // Nothing to release on a server that was never restored.
  await expect(page.getByRole("button", { name: "Release the hold" })).toHaveCount(0);
});

test("a restore report translates actions and skipped steps without changing journal identifiers (ENT-043)", async ({ page, request }) => {
  const at = Date.UTC(2026, 11, 21, 8);
  const step = { workspace: "default", at, type: "authorization.access.changed", summary: "Original diagnostic" };
  const report: RestoreReport = {
    id: "restore-1", state: "held", restoredAt: at, backup: { id: "backup-123", takenAt: at - 60_000, database: "sqlite" },
    journal: { read: 2, source: "journal.jsonl", problems: [{ kind: "gap", from: 11, to: 12, message: "Gap diagnostic" }] },
    applied: [{ ...step, seq: 10, action: "access", parameters: { subject: "OpenAI", resource: "drive.file 234" } }],
    passedOver: [{ ...step, seq: 13, action: "suspend", parameters: { user: "Microsoft" }, skipped: "noMember", reason: "Skip diagnostic" }],
    invalidated: { sessions: 23 }, paused: 0,
  };
  await page.route("**/workspace-api/capabilities/workspace.restore.get", route => route.fulfill({ json: report }));
  try {
    const { preferences: current } = await preferences(request);
    const saved = await request.post(SERVER + "/workspace-api/capabilities/localization.preferences.update", { data: { changes: {
      uiLocale: { value: "ja-JP", expectedVersion: current.uiLocale.version },
      formatLocale: { value: "en-US-u-nu-arab", expectedVersion: current.formatLocale.version },
    } } });
    expect(saved.ok()).toBeTruthy();
    await page.goto("/#/admin/p/console.restore");
    await expect(page.getByRole("table", { name: "復元の内容" })).toContainText("セッション：\u0662\u0663");
    await expect(page.getByText("項目 11 ～ 12 がありません。")).toBeVisible();
    const applied = page.getByRole("table", { name: "再適用した項目" });
    await expect(applied).toContainText("OpenAI の drive.file 234 へのアクセス権を取り消す。");
    await expect(applied).toContainText("authorization.access.changed");
    const skipped = page.getByRole("table", { name: "スキップした項目" });
    await expect(skipped).toContainText("Microsoft の利用を停止する。");
    await expect(skipped).toContainText("バックアップにこのメンバー登録がありません。");
    await expect(page.locator("body")).not.toContainText("diagnostic");
  } finally {
    await resetPreferences({ request });
  }
});

test("Why can or cannot explains, for a person and a file, each of open, change, download and share with its reasons (ENT-045)", async ({ page, request }) => {
  const id = await upload(request, "Budget 2027.txt", "Budget: 42");
  await page.goto("/#/admin");
  await openAdminPage(page, "Security", "Access policies", "Why can or cannot");
  await expect(page.getByRole("heading", { name: "Why can or cannot", exact: true, level: 1 })).toBeVisible();
  const form = page.getByRole("form", { name: "Ask about a person and a file" });
  await expect(form.getByRole("button", { name: "Explain" })).toBeDisabled();
  await form.getByLabel("Person").selectOption({ index: 1 });
  // A link works as well as an id.
  await form.getByLabel("File").fill(`${SERVER}/d/${id}`);
  await form.getByRole("button", { name: "Explain" }).click();

  const actions = page.getByRole("table", { name: "Each action with its reasons" });
  for (const action of ["Open", "Change", "Download", "Share"]) {
    const line = actions.getByRole("row").filter({ has: page.getByRole("rowheader", { name: action, exact: true }) });
    await expect(line).toContainText("Yes");
    await expect(line).toContainText("Membership");
    await expect(line).toContainText("They own the file.");
  }
  await expect(page.getByText("They own the file.").first()).toBeVisible();
  await expect(page.getByRole("table", { name: "The file's settings" })).toContainText("take_out");
  await expect(page.getByText("Nothing more limits where they may open it.")).toBeVisible();
  await expect(page.getByText("No access to this file was taken away.")).toBeVisible();

  // A file that is not the organization's is not found, and says so.
  await form.getByLabel("File").fill("not-a-file");
  await form.getByRole("button", { name: "Explain" }).click();
  await expect(page.getByRole("alert")).toBeVisible();
});

test("access reasons translate roles and sources while preserving setting keys (ENT-045)", async ({ page, request }) => {
  const file = await upload(request, "OpenAI Microsoft.txt", "Univer");
  try {
    await setLanguage(request, "ja-JP");
    await page.goto("/#/admin/p/console.access");
    const form = page.getByRole("form", { name: "ユーザーとファイルを指定して確認" });
    await form.getByLabel("ユーザー", { exact: true }).selectOption({ index: 1 });
    await form.getByLabel("ファイル", { exact: true }).fill(file);
    await form.getByRole("button", { name: "理由を表示" }).click();
    const actions = page.getByRole("table", { name: "各操作とその理由" });
    await expect(actions).toContainText("組織の有効なメンバーです。");
    await expect(actions).toContainText("このユーザーはファイルのオーナーです。");
    const settings = page.getByRole("table", { name: "このファイルの設定" });
    await expect(settings.getByText("take_out", { exact: true })).toHaveAttribute("dir", "ltr");
    await expect(settings).not.toContainText(/\b(?:editor|manager|viewer|commenter|default)\b/);
  } finally {
    await resetPreferences({ request });
  }
});

test("Why can or cannot is in the command line's catalog, for the organization's administrators (ENT-045)", async ({ request }) => {
  const catalog = await (await request.get(`${SERVER}/workspace-api/capabilities`)).json() as { id: string; channels: string[] }[];
  for (const id of ["admin.access.explain", "workspace.restore.get", "workspace.restore.release", "workspace.journal.check"]) {
    expect(catalog.find((entry) => entry.id === id)?.channels, id).toContain("cli");
  }
});
