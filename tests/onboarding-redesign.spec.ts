import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { deflateSync } from "node:zlib";
import type { LocalizationPreferencesView } from "../platform/core/src/localization-settings";
import { STARTER_PACKS, starterTeamScenario, type AppliedStarterPack } from "../platform/core/src/starter-packs";
import { expect, test, type Page } from "@playwright/test";
import { chooseInitialLayout, CORE, fillAdministrator, freshServer, makeAdministrator, openAgentSetup, skipStarterPack, WITH_AI } from "./support/first-run";
import { openAccountSettings } from "./support/workspace";
import { STUB_KEY, startModelStub } from "./support/model-stub.mjs";

/*
 * End-to-end Chrome verification of the Open Workspace onboarding redesign:
 * 1. Split-stage Sign-in visual stage (light/dark themes + prefers-reduced-motion) & Track A Setup
 *    (track headers, progress bar, 680px column, DeepSeek tiers, in-place speech verification,
 *    on-demand vs background feature grouping, merged Org AI Safety Boundaries, and Starter Pack apply/cleanup).
 * 2. Redesigned Agent Identity card (directly editable Name, no nested fieldset, 7 single-row swatches,
 *    collapsed More appearance drawer) & SkillPickerModal (search, categories, live SKILL.md preview).
 * 3. Track B Personal Onboarding (#/onboarding), raster PNG avatar upload and profile editing in Settings,
 *    BP70 model-free onboarding, and Admin Directory Settings name-edit lock enforcement.
 * 4. Admin Bulk CSV Import + one-time 8-character activation code & #/activate/<token> link end-to-end.
 */

const MOCK_KEY = "onboarding-redesign-stub-key";
const MEMBER_PASSWORD = "meadow lantern river stone";
const SAMPLE_TEAM_MODULES = `${CORE},files,drive,office,exchange,covers,features,approvals,automation,chat,calendar,projects,todos,notifications`;

/** Builds a valid 16x16 solid-blue PNG buffer so browser canvas cropping & magic-byte validation both succeed. */
function makeSolidPng(width = 16, height = 16): Buffer {
  const crcTable = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
    crcTable[i] = c >>> 0;
  }
  const crc32 = (buf: Buffer) => {
    let c = 0xffffffff;
    for (let i = 0; i < buf.length; i++) c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  };
  const chunk = (type: string, data: Buffer) => {
    const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE(crc32(body), body.length + 4);
    return out;
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 2; // RGB
  const row = Buffer.concat([Buffer.from([0]), Buffer.alloc(width * 3, Buffer.from([26, 115, 232]))]);
  const raw = Buffer.concat(Array.from({ length: height }, () => row));
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw)),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function readBody(request: IncomingMessage): Promise<Buffer> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    request.on("data", (chunk: Buffer) => chunks.push(chunk));
    request.on("end", () => resolve(Buffer.concat(chunks)));
    request.on("error", reject);
  });
}

function sendJson(response: ServerResponse, status: number, body: unknown) {
  response.writeHead(status, { "Content-Type": "application/json" });
  response.end(JSON.stringify(body));
}

async function startOnboardingMockProvider(models: readonly string[]) {
  let speechMode: "ok" | "fail-500" = "ok";
  const server = createServer(async (request, response) => {
    try {
      const url = new URL(request.url ?? "/", "http://127.0.0.1");
      const authorized = request.headers.authorization === `Bearer ${MOCK_KEY}`;

      if (request.method === "GET" && url.pathname === "/v1/models") {
        if (!authorized) return sendJson(response, 401, { error: { message: "Incorrect API key provided." } });
        return sendJson(response, 200, {
          object: "list",
          data: models.map((id) => ({ id, object: "model", created: 0, owned_by: "mock" })),
        });
      }

      if (request.method === "POST" && url.pathname === "/v1/chat/completions") {
        if (!authorized) return sendJson(response, 401, { error: { message: "Incorrect API key provided." } });
        const raw = await readBody(request);
        const body = raw.length ? JSON.parse(raw.toString("utf8")) as { model?: string } : {};
        return sendJson(response, 200, {
          id: "chatcmpl-onboarding-mock",
          object: "chat.completion",
          created: 0,
          model: body.model ?? models[0],
          choices: [{
            index: 0,
            message: { role: "assistant", content: "Hello from DeepSeek. I am ready to help once setup finishes." },
            finish_reason: "stop",
          }],
          usage: { prompt_tokens: 10, completion_tokens: 12, total_tokens: 22 },
        });
      }

      if (request.method === "POST" && url.pathname === "/v1/audio/transcriptions") {
        if (!authorized) return sendJson(response, 401, { error: { message: "Incorrect API key provided." } });
        const raw = await readBody(request);
        const form = await new Response(raw, {
          headers: { "content-type": String(request.headers["content-type"] ?? "") },
        }).formData();
        const file = form.get("file");
        if (speechMode === "fail-500") {
          return sendJson(response, 500, { error: { message: "Speech backend temporarily unavailable." } });
        }
        if (!file || typeof file === "string" || file.size === 0) {
          return sendJson(response, 400, { error: { message: "Audio file is required." } });
        }
        return sendJson(response, 200, {
          task: "transcribe",
          text: "",
          language: "en",
          duration: 0.5,
          segments: [],
        });
      }

      if (request.method === "POST" && url.pathname === "/v1/audio/speech") {
        if (!authorized) return sendJson(response, 401, { error: { message: "Incorrect API key provided." } });
        const raw = await readBody(request);
        const body = raw.length ? JSON.parse(raw.toString("utf8")) as { model?: string; input?: string } : {};
        if (speechMode === "fail-500") {
          return sendJson(response, 500, { error: { message: "TTS backend temporarily unavailable." } });
        }
        if (!body.model || !body.input) {
          return sendJson(response, 400, { error: { message: "Model and input are required." } });
        }
        const fakeMp3 = Buffer.from([0xff, 0xfb, 0x90, 0x64, 0x00, 0x00, 0x00, 0x00]);
        response.writeHead(200, { "Content-Type": "audio/mpeg", "Content-Length": String(fakeMp3.byteLength) });
        response.end(fakeMp3);
        return;
      }

      return sendJson(response, 404, { error: { message: "Not found." } });
    } catch (error) {
      return sendJson(response, 500, { error: { message: error instanceof Error ? error.message : String(error) } });
    }
  });

  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as { port: number };
  return {
    url: `http://127.0.0.1:${port}/v1`,
    setSpeechMode(mode: "ok" | "fail-500") { speechMode = mode; },
    close: () => new Promise<void>((resolve) => { server.closeAllConnections?.(); server.close(() => resolve()); }),
  };
}

function capabilityCaller(page: Page, origin: string) {
  return async <T = unknown>(id: string, data: object = {}): Promise<T> => {
    const response = await page.request.post(`${origin}/workspace-api/capabilities/${id}`, {
      data,
      headers: { origin },
    });
    expect(response.ok(), `${id}: ${await response.text()}`).toBe(true);
    return response.json() as Promise<T>;
  };
}

test.describe("First administrator regional defaults", () => {
  test.use({ locale: "en-GB", timezoneId: "Asia/Tokyo" });

  test("a Chinese-speaking administrator in the US can retry saving personal settings and install English samples", async ({ page }, info) => {
    test.setTimeout(160_000);
    const server = await freshServer(SAMPLE_TEAM_MODULES, "embedded");
    try {
      await page.goto(server.link);
      await page.getByLabel("Your interface language").selectOption("zh-CN");
      await expect(page.getByRole("heading", { name: "选择工作区界面布局" })).toBeVisible();
      await page.getByTestId("setup-interface-pack-slack").click();
      await page.getByTestId("setup-interface-continue").click();
      await expect(page.getByLabel("你的姓名")).toBeVisible();
      await expect(page.locator("form.setup-step select, form.setup-step details")).toHaveCount(0);
      await info.attach("simple-admin-slack", { body: await page.locator("form.setup-step").screenshot(), contentType: "image/png" });
      await page.getByLabel("你的姓名").fill("Ada Lovelace");
      await page.getByLabel("你的电子邮件地址").fill("ada@example.com");
      const password = page.getByRole("button", { name: "改用密码" });
      if (await password.isVisible()) await password.click();
      await page.getByLabel("创建密码").fill(MEMBER_PASSWORD);
      await page.getByLabel("确认", { exact: true }).fill(MEMBER_PASSWORD);
      await page.getByLabel("组织名称").fill("Analytical Engines");
      await page.route("**/capabilities/localization.preferences.update", route => route.abort(), { times: 1 });
      await page.getByRole("button", { name: "创建账号" }).click();
      await expect(page.getByRole("alert")).toContainText("账号已创建", { timeout: 30_000 });
      await page.getByRole("button", { name: "重试保存" }).click();
      const language = page.getByLabel("启动包语言");
      await expect(language).toHaveValue("en-US", { timeout: 30_000 });
      await page.reload();
      await expect(language).toHaveValue("en-US");
      await expect(page.getByRole("region", { name: "Globex renewal" })).toContainText("Q4 renewal forecast");
      await info.attach("mixed-language-starter", { body: await page.locator(".og-sp-quick").screenshot(), contentType: "image/png" });
      const call = capabilityCaller(page, server.origin);
      const { preferences } = await call<LocalizationPreferencesView>("localization.preferences.get");
      expect([preferences.uiLocale.own, preferences.formatLocale.own, preferences.timeZone.own]).toEqual(["zh-CN", undefined, undefined]);
      const settings = await call<{ key: string; own?: { value: string } }[]>("admin.setting.list", { scope: "organization" });
      expect(["uiLocale", "formatLocale", "timeZone"].map(field => settings.find(item => item.key === "localization." + field)?.own?.value))
        .toEqual([undefined, undefined, undefined]);
      await page.getByRole("button", { name: "自定义启动包" }).click();
      await expect(page.getByLabel("行业案例")).toHaveValue("simulated-company");
      await expect(language).toHaveValue("en-US");
      await page.getByRole("checkbox", { name: /审批模板/ }).uncheck();
      await page.getByRole("checkbox", { name: /模拟团队/ }).check();
      await expect(page.getByText("20 位员工", { exact: false })).toBeVisible();
      await page.getByText("查看所选内容").click();
      const selected = page.locator(".og-sp-contents");
      await expect(selected.locator(".og-team-message")).toHaveCount(2);
      await expect(selected.locator(".og-sp-caption")).toHaveCount(3);
      await expect(selected).toContainText("Q4 renewal forecast");
      await expect(selected).not.toContainText("审批模板");
      await expect(selected.locator("details, .og-review, .og-demo-work")).toHaveCount(0);
      await page.getByText("查看所选内容").click();
      await page.getByRole("button", { name: "进入模拟团队" }).click();
      await expect(page).toHaveURL(/#\/chat\/c\//, { timeout: 90_000 });
      await expect(page.getByText("Can we invoice Globex in October?", { exact: true })).toBeVisible({ timeout: 35_000 });
      const { packs } = await call<{ packs: { id: string; applied?: AppliedStarterPack }[] }>("organization.starterpack.list");
      const resources = packs.find(pack => pack.id === "simulated-company")?.applied?.resources;
      expect(resources?.team?.memberIds).toHaveLength(20);
      expect(resources?.approvalTemplateIds).toHaveLength(0);
      await page.goto(server.origin + "/#/settings");
      await expect(page.getByLabel("界面语言", { exact: true })).toHaveText("简体中文");
      await page.getByLabel("地区格式", { exact: true }).selectOption({ label: "美国" });
      await expect(page.getByLabel("时区", { exact: true })).toHaveValue("Asia/Tokyo");
      await page.getByRole("checkbox", { name: "跟随此设备的时区" }).uncheck();
      await page.getByLabel("时区", { exact: true }).fill("America/Los_Angeles");
      await page.getByRole("button", { name: "保存", exact: true }).click();
      await expect(page.getByText("偏好已保存。")).toBeVisible();
      await page.reload();
      await expect(page.getByLabel("地区格式", { exact: true })).toHaveValue("en-US");
      await expect(page.getByLabel("时区", { exact: true })).toHaveValue("America/Los_Angeles");
      await page.locator("#settings-uiLocale").getByRole("button", { name: "跟随组织" }).click();
      await expect(page.getByLabel("Interface language", { exact: true })).toHaveText("English");
      await expect(page.getByLabel("Time zone", { exact: true })).toHaveValue("America/Los_Angeles");
      const reset = await call<LocalizationPreferencesView>("localization.preferences.get");
      expect(reset.preferences.uiLocale.own).toBeUndefined();
      expect(reset.preferences.timeZone.own).toBe("America/Los_Angeles");
    } finally {
      await server.stop();
    }
  });

  test("untouched preferences follow Admin changes while a personal language leaves starter packs alone", async ({ page }, info) => {
    test.setTimeout(160_000);
    const server = await freshServer(SAMPLE_TEAM_MODULES, "embedded", {
      WORKSPACE_I18N_DEFAULT_FORMAT_LOCALE: "fr-FR", WORKSPACE_TIME_DEFAULT_ZONE: "Europe/Paris",
    });
    try {
      await page.goto(server.link);
      await chooseInitialLayout(page);
      await expect(page.locator("form.setup-step select, form.setup-step details")).toHaveCount(0);
      await info.attach("simple-admin-en", { body: await page.locator("form.setup-step").screenshot(), contentType: "image/png" });
      await fillAdministrator(page);
      await page.getByLabel("Organization name").clear();
      await page.getByRole("button", { name: "Create account" }).click();
      await expect(page.getByRole("alert")).toHaveText("Enter your organization's name.");
      await page.getByLabel("Organization name").fill("Analytical Engines");
      await page.getByRole("button", { name: "Create account" }).click();
      await expect(page.getByLabel("Pack language")).toHaveValue("en-US", { timeout: 30_000 });
      const call = capabilityCaller(page, server.origin);
      const inherited = async (language: string, region: string, zone: string) => {
        const { preferences, context } = await call<LocalizationPreferencesView>("localization.preferences.get");
        expect([preferences.uiLocale.own, preferences.formatLocale.own, preferences.timeZone.own]).toEqual([undefined, undefined, undefined]);
        expect([context.uiLocale, context.formatLocale, context.timeZone]).toEqual([language, region, zone]);
      };
      await inherited("en-US", "fr-FR", "Europe/Paris");
      await page.goto(server.origin + "/#/admin/localization");
      for (const [name, value] of [["Format region", "de-DE"], ["Time zone", "Asia/Shanghai"], ["Interface language", "zh-CN"]]) {
        const row = page.getByRole("region", { name, exact: true });
        await row.getByRole("button", { name: "Change", exact: true }).click();
        const field = row.getByLabel(name, { exact: true });
        if (name === "Interface language") await field.selectOption(value);
        else {
          await expect(row.locator(`datalist option[value="${value}"]`)).toHaveCount(1);
          await field.fill(value);
        }
        await row.getByRole("button", { name: "Save", exact: true }).click();
        await expect(field).toHaveCount(0);
      }
      await inherited("zh-CN", "de-DE", "Asia/Shanghai");
      await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
      await page.goto(server.origin + "/#/setup");
      await expect(page.getByLabel("启动包语言")).toHaveValue("zh-CN");
      await call("localization.preferences.update", { changes: { uiLocale: { value: "en-US", expectedVersion: 0 } } });
      await page.reload();
      await expect(page.getByLabel("Pack language")).toHaveValue("zh-CN");
      await expect(page.getByRole("region", { name: "Globex 续约" })).toContainText("第四季度续约预测表");
      await info.attach("starter-pack-language", { body: await page.screenshot(), contentType: "image/png" });
      await page.getByRole("button", { name: "Open sample workspace" }).click();
      await expect(page).toHaveURL(/#\/chat\/c\//, { timeout: 90_000 });
      await expect(page.getByText("Globex 的 10 月账单能发吗？", { exact: true })).toBeVisible({ timeout: 35_000 });
      const files = await call<{ name: string }[]>("drive.file.list");
      expect(files.map(file => file.name)).toEqual(expect.arrayContaining(["Globex 续约决策备忘录", "第四季度续约预测表", "Globex 续约评审"]));
    } finally {
      await server.stop();
    }
  });
});

test("Track A setup visual stage, dual-theme & reduced motion, DeepSeek tiers, in-place speech probe, feature grouping & safety boundaries, and starter pack apply/cleanup", async ({ page, browser }) => {
  test.setTimeout(240_000);
  const deepseekMock = await startOnboardingMockProvider(["deepseek-chat", "deepseek-reasoner"]);
  const speechMock = await startOnboardingMockProvider(["whisper-1"]);
  const server = await freshServer(`${WITH_AI},approvals`, "embedded");
  try {
    const call = capabilityCaller(page, server.origin);

    // 1. Track A #/setup shows organization steps, progress bar, and 680px desktop content column.
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await expect(page).toHaveURL(`${server.origin}/#/setup`);
    await expect(page.locator(".setup .atmo-aurora")).toBeVisible();
    await expect(page.locator(".setup .atmo-spotlight")).toBeVisible();
    await expect(page.locator(".setup .atmo-hairline-svg")).toBeVisible();

    const rail = page.getByRole("navigation", { name: "Steps of the set-up" });
    await expect(rail.locator(".setup-track-label")).toHaveCount(0);
    await expect(rail.locator(".setup-progress")).toContainText("0 of 4 done");
    await expect(rail.locator(".setup-progress-track")).toBeVisible();
    const contentWidth = Math.round((await page.locator(".setup-content").boundingBox())!.width);
    expect(contentWidth).toBe(680);

    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "A model that works" })).toBeVisible({ timeout: 30_000 });
    await expect(rail.locator(".setup-progress")).toContainText("2 of 4 done");

    // 2. Sign-in split-stage (.sign-in-staged) renders aurora, hairline, and spotlight in light/dark themes and respects reduced motion.
    const anonCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const signInPage = await anonCtx.newPage();
    try {
      await signInPage.goto(`${server.origin}/#/`, { waitUntil: "domcontentloaded" });
      await expect(signInPage.locator("main.sign-in.sign-in-staged")).toBeVisible({ timeout: 20_000 });
      await expect(signInPage.locator(".sign-in-staged .atmo-aurora")).toBeVisible();
      await expect(signInPage.locator(".sign-in-staged .atmo-hairline-svg")).toBeVisible();
      await expect(signInPage.locator(".sign-in-staged .atmo-spotlight")).toBeVisible();

      const lightBg = await signInPage.locator("main.sign-in").evaluate((el) => getComputedStyle(el).backgroundColor);
      await signInPage.evaluate(() => { document.documentElement.dataset.theme = "dark"; });
      await expect.poll(async () =>
        signInPage.locator("main.sign-in").evaluate((el) => getComputedStyle(el).backgroundColor),
      ).not.toBe(lightBg);

      await signInPage.emulateMedia({ reducedMotion: "reduce" });
      await expect(signInPage.locator(".atmo-aurora-field-a")).toHaveCSS("animation-name", "none");
      await expect(signInPage.locator(".atmo-hairline-layer").first()).toHaveCSS("transition-duration", "0s");
    } finally {
      await anonCtx.close();
    }

    // 3. Step O2 (models.connection): Plan A exposes direct Primary + Fast model selectors (no static 3-tier list or unsupported reasoning effort on DeepSeek).
    await page.getByLabel("Provider").selectOption({ label: "OpenAI-compatible server" });
    await page.getByLabel("Address of its API").fill(deepseekMock.url);
    await page.getByLabel("API key, if it needs one").fill(MOCK_KEY);
    await page.getByRole("button", { name: "Connect" }).click();
    await expect(page.locator(".setup-typed")).toHaveAttribute("aria-busy", "false", { timeout: 30_000 });
    await expect(page.locator(".setup-typed")).toContainText("DeepSeek");
    await expect(page.getByRole("heading", { name: "The main model" })).toBeVisible();
    await expect(page.getByLabel("Primary model")).toBeVisible();
    await expect(page.getByLabel("Fast model (optional)")).toBeVisible();
    await expect(page.getByLabel("Reasoning effort")).toHaveCount(0);
    await expect(page.locator(".md-tier-list")).toHaveCount(0);
    await page.getByRole("button", { name: "Confirm the main model" }).click();

    // 4. Step O3 (models.speech): DeepSeek has no transcription or TTS model -> curated built-in dropdowns + custom ID + in-place live probes.
    await expect(page.getByRole("heading", { name: "Speech-to-text model" })).toBeVisible();
    await expect(page.getByText(/DeepSeek and Anthropic do not provide \/audio\/transcriptions/)).toBeVisible();

    // Verify OpenAI pre-selects its curated recommended STT model, and Custom model ID reveals a free-text input.
    const sttModelSelect = page.getByLabel("Transcription model");
    await expect(sttModelSelect).toHaveValue("gpt-4o-mini-transcribe");
    await sttModelSelect.selectOption("__custom__");
    await expect(page.getByLabel("Custom transcription model ID")).toBeVisible();

    await page.getByLabel("Speech-to-text provider").selectOption({ label: "OpenAI-compatible server" });
    await expect(sttModelSelect).toHaveValue("");
    await expect(sttModelSelect.locator("option")).toContainText(["Auto-detect from provider", "whisper-large-v3-turbo", "whisper-1", "Custom model ID…"]);
    await page.getByLabel("Address of its API").fill(speechMock.url);
    await page.getByLabel("API key, if it needs one").fill(MOCK_KEY);

    speechMock.setSpeechMode("fail-500");
    await page.getByRole("button", { name: "Verify and connect" }).click();
    await expect(page.getByRole("alert")).toContainText("Nothing was kept");
    expect((await call<{ id: string }[]>("models.connection.list")).length).toBe(1);

    speechMock.setSpeechMode("ok");
    await page.getByRole("button", { name: "Verify and connect" }).click();
    await expect(page.locator(".md-speech-verified")).toContainText("Speech-to-text model verified");
    await expect(page.locator(".md-speech-verified")).toContainText("whisper-1");
    expect((await call<{ id: string }[]>("models.connection.list")).length).toBe(2);

    // Verify Reading aloud (text-to-speech) section is clearly prompted with None (skip for now) default + curated presets & live probe.
    const ttsRegion = page.getByRole("region", { name: "Reading aloud (text-to-speech)" });
    await expect(ttsRegion).toBeVisible();
    const ttsSelect = ttsRegion.getByLabel("Reading-aloud model");
    await expect(ttsSelect).toHaveValue("");
    await ttsSelect.selectOption("__connect__");
    const ttsForm = ttsRegion.locator("form.md-tts-form");
    const ttsProvider = ttsForm.getByLabel("Text-to-speech provider");
    const ttsModelSelect = ttsForm.getByLabel("Text-to-speech model");
    await expect(ttsModelSelect).toHaveValue("gpt-4o-mini-tts");
    await ttsProvider.selectOption({ label: "Google Gemini" });
    await expect(ttsModelSelect).toHaveValue("gemini-3.8-flash-tts");
    await ttsProvider.selectOption({ label: "OpenRouter" });
    await expect(ttsModelSelect).toHaveValue("google/gemini-3.8-flash-tts");

    await ttsProvider.selectOption({ label: "OpenAI-compatible server" });
    await ttsForm.getByLabel("Text-to-speech API address").fill(speechMock.url);
    await ttsForm.getByLabel("Text-to-speech API key, if needed").fill(MOCK_KEY);
    await ttsModelSelect.selectOption("gpt-4o-mini-tts");
    speechMock.setSpeechMode("fail-500");
    await ttsForm.getByRole("button", { name: "Verify and connect voice" }).click();
    await expect(ttsRegion.getByRole("alert")).toContainText("Nothing was kept");
    expect((await call<{ id: string }[]>("models.connection.list")).length).toBe(2);

    speechMock.setSpeechMode("ok");
    await ttsForm.getByRole("button", { name: "Verify and connect voice" }).click();
    await expect(ttsRegion.locator(".md-speech-verified")).toContainText("Reading-aloud model verified");
    await expect(ttsRegion.locator(".md-speech-verified")).toContainText("gpt-4o-mini-tts");
    expect((await call<{ id: string }[]>("models.connection.list")).length).toBe(3);

    await page.getByRole("button", { name: "Continue", exact: true }).click();

    // 5. Step O4 (models.features): On-demand vs Background grouping, Select All / Clear, & merged Org AI Safety Boundaries.
    await expect(page.getByRole("heading", { name: "Features, the few that matter" })).toBeVisible();
    const onDemand = page.getByRole("region", { name: "On-demand AI features" });
    const background = page.getByRole("region", { name: "Automatic background features" });
    await expect(onDemand).toBeVisible();
    await expect(onDemand.getByRole("checkbox", { name: "Copilot", exact: true })).toBeChecked();

    if (await background.count()) {
      const bgBoxes = background.getByRole("checkbox");
      const bgCount = await bgBoxes.count();
      for (let i = 0; i < bgCount; i++) await expect(bgBoxes.nth(i)).not.toBeChecked();
    }

    await page.getByRole("button", { name: "Clear all", exact: true }).click();
    await expect(page.locator(".md-batch-count")).toContainText(/^0 of \d+ ready selected$/);
    await onDemand.getByRole("button", { name: "Select all On-demand AI features" }).click();
    await expect(onDemand.getByRole("checkbox", { name: "Copilot", exact: true })).toBeChecked();
    await onDemand.getByRole("button", { name: "Clear On-demand AI features" }).click();
    await expect(onDemand.getByRole("checkbox", { name: "Copilot", exact: true })).not.toBeChecked();
    await page.getByRole("button", { name: "Select suggested on-demand features", exact: true }).click();
    await expect(onDemand.getByRole("checkbox", { name: "Copilot", exact: true })).toBeChecked();

    const boundaries = page.getByRole("region", { name: "Organization AI safety boundaries" });
    await expect(boundaries).toBeVisible();
    await expect(boundaries).not.toContainText("Saved version");
    await expect(boundaries.getByLabel("Agent autonomy ceiling")).toBeVisible();
    await expect(boundaries.getByLabel("Proactive background check-ins")).toBeVisible();
    await boundaries.getByLabel("Member-created personal skills").selectOption("true");
    await expect(boundaries.getByRole("status")).toContainText("Will take effect on confirm:");
    await page.getByRole("button", { name: /^Turn on \d+ features?$/ }).click();

    // 6. Step O5 (organization.starterPack): apply Finance pack, verify Policies Drive, and safely remove pack preserving user files.
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible();
    await page.getByRole("button", { name: "Customize starter pack" }).click();
    await page.getByLabel("Industry example").selectOption("finance");
    const preview = page.getByRole("region", { name: "Finance, Expense & Compliance" });
    await expect(preview).toBeVisible();
    await expect(preview.getByLabel(/Policies Team Drive/)).toBeChecked();
    await preview.getByText("View selected items", { exact: true }).click();
    await expect(preview.locator(".og-sp-page")).toHaveCount(3);
    await expect(preview.locator(".og-sp-contents details, .og-review")).toHaveCount(0);
    await page.getByRole("button", { name: "Apply starter pack", exact: true }).click();
    const sampleFiles = page.getByRole("group", { name: "Your review files are ready in My Drive" });
    await expect(sampleFiles.getByRole("link")).toHaveCount(3, { timeout: 30_000 });
    await expect(page.locator(".og-review")).toHaveCount(0);
    const model = await sampleFiles.getByRole("link", { name: /Open the model/ }).getAttribute("href");
    const sheet = { id: model!.split("/").at(-1), range: "E8:H8" };
    const balance = await call<{ values: (number | string)[][] }>("office.sheet.read", sheet);
    expect(balance.values[0][0]).toBe(13500);
    expect(balance.values[0][2]).toBe(700);
    expect(balance.values[0][3]).toBe(-12800);
    await page.getByRole("button", { name: "Next", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible({ timeout: 30_000 });

    // Create a user-owned document before cleanup to confirm removal never touches real user data.
    const userDoc = await call<{ id: string }>("office.document.create", {
      kind: "doc",
      name: "Board Notes To Keep",
      text: "Important real workspace data.",
    });

    await page.goto(`${server.origin}/#/shared-drives`, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Policies", { exact: true }).first()).toBeVisible({ timeout: 20_000 });

    await page.goto(`${server.origin}/#/admin/p/organization.starterPacks`, { waitUntil: "domcontentloaded" });
    const appliedSection = page.getByRole("region", { name: "Applied starter packs" });
    await expect(appliedSection).toContainText("Finance, Expense & Compliance");
    const close = page.getByRole("region", { name: "Can the controller sign off today?" });
    await close.getByRole("button", { name: "Bank · 128,000" }).click();
    await expect(close.locator(".og-review-chart > strong")).toHaveText("700");
    await appliedSection.getByRole("button", { name: "Remove starter pack", exact: true }).click();
    await page.getByRole("dialog").getByRole("button", { name: "Remove starter pack" }).click();
    await expect(page.getByRole("status")).toContainText("Removed starter pack");
    await expect(appliedSection).toHaveCount(0);

    const remainingFiles = await call<{ id: string }[]>("drive.file.list");
    expect(remainingFiles.some((file) => file.id === userDoc.id)).toBe(true);
    const remainingDrives = await call<{ name: string }[]>("drive.drive.list");
    expect(remainingDrives.some((drive) => drive.name === "Policies")).toBe(false);
  } finally {
    await server.stop();
    await deepseekMock.close();
    await speechMock.close();
  }
});

test("Redesigned agent identity card and SkillPickerModal search, category filters, and live SKILL.md preview", async ({ page }) => {
  test.setTimeout(120_000);
  const stub = await startModelStub();
  const server = await freshServer(WITH_AI);
  try {
    const call = capabilityCaller(page, server.origin);
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "A model that works" })).toBeVisible({ timeout: 30_000 });

    const connection = await call<{ id: string }>("models.connection.create", {
      preset: "openai-compatible",
      name: "Agent Stub",
      address: stub.url,
      key: STUB_KEY,
    });
    await call("models.connection.test", { id: connection.id });
    await call("models.setup.main", { main: { connection: connection.id, model: "gpt-4.1" } });

    await page.reload({ waitUntil: "domcontentloaded" });
    await openAgentSetup(page, server.origin);

    // Agent Name input is directly editable and Face controls have no nested <fieldset>.
    const nameInput = page.getByLabel("Name", { exact: true });
    await expect(nameInput).toBeVisible();
    await expect(nameInput).toBeEditable();
    await nameInput.fill("Atlas Prime");
    await expect(page.locator(".cp-identity-card fieldset")).toHaveCount(0);

    // Primary color row shows exactly 7 swatches on a single row; More appearance drawer starts collapsed.
    const primarySwatches = page.getByRole("radiogroup", { name: "Color", exact: true }).getByRole("radio");
    await expect(primarySwatches).toHaveCount(7);
    const swatchYs = await primarySwatches.evaluateAll((nodes) => nodes.map((n) => Math.round(n.getBoundingClientRect().y)));
    expect(new Set(swatchYs).size).toBe(1);

    const moreDrawer = page.locator("details.cp-face-more");
    await expect(moreDrawer).not.toHaveAttribute("open", "");
    await page.getByText("More appearance", { exact: true }).click();
    await expect(moreDrawer).toHaveAttribute("open", "");
    await expect(page.getByRole("combobox", { name: "Shape" })).toBeVisible();
    await expect(page.getByRole("radiogroup", { name: "Eyes", exact: true })).toBeVisible();

    // Compact 2-row summary card -> SkillPickerModal with search, category filters, live SKILL.md preview, and active summary update.
    const prefRegion = page.getByRole("region", { name: "How should your agent work?" });
    await expect(prefRegion.locator(".cp-pref-row")).toHaveCount(2);
    await prefRegion.getByRole("button", { name: "Choose skills…" }).click();

    const modal = page.getByRole("dialog", { name: "Choose agent skills" });
    await expect(modal).toBeVisible();
    await expect(modal.getByRole("tab", { name: "Enterprise templates (28)" })).toHaveAttribute("aria-selected", "true");
    await expect(modal.getByRole("tab", { name: "Import SKILL.md" })).toBeVisible();

    const categories = modal.getByRole("group", { name: "Template categories" });
    await expect(categories.getByRole("button", { name: "Marketing & Data", exact: true })).toBeVisible();
    await categories.getByRole("button", { name: "Finance & Legal", exact: true }).click();
    const skillList = modal.getByRole("region", { name: "Available skills" });
    await expect(skillList).toContainText("Expense & quote check");
    await expect(skillList).toContainText("Contract risk brief");
    await expect(skillList).not.toContainText("Project summary");

    await modal.getByRole("searchbox", { name: "Search skills by name or outcome…" }).fill("Contract");
    await expect(skillList.getByRole("listitem")).toHaveCount(1);
    await skillList.getByRole("button", { name: /Contract risk brief/ }).click();

    const detail = modal.getByRole("region", { name: "Skill details" });
    await expect(detail.locator(".cp-picker-md")).toContainText("---");
    await expect(detail.locator(".cp-picker-md")).toContainText("name: contract-risk-brief");
    await expect(detail.locator(".cp-picker-md")).toContainText('title: "Contract risk brief"');

    const listSwitch = skillList.getByRole("switch", { name: "Turn on Contract risk brief" });
    const detailSwitch = detail.getByRole("switch");
    for (const control of [listSwitch, detailSwitch]) {
      await expect(control).not.toBeChecked();
      await expect(control).toHaveCSS("width", "44px");
      await expect(control).toHaveCSS("height", "26px");
    }
    await listSwitch.click();
    await expect(detailSwitch).toBeChecked();
    await expect(modal.getByRole("status")).toContainText("1 skill active");

    // Verify 1-click open-source SKILL.md import tab parses and activates a pasted SKILL.md.
    await modal.getByRole("tab", { name: "Import SKILL.md" }).click();
    await modal.getByRole("textbox").fill("Missing frontmatter");
    await expect(modal.getByRole("alert")).toContainText("A SKILL.md starts with its frontmatter between --- lines.");
    await modal.getByRole("textbox").fill("---\nname: vendor-sla-check\n---\nReview the contract.");
    await expect(modal.getByRole("alert")).toContainText("A skill needs a line that says when it applies.");
    await modal.getByRole("textbox").fill([
      "---",
      "name: vendor-sla-check",
      "description: >-",
      "  Review vendor SLAs for uptime, penalty credits, and escalation paths.",
      "metadata:",
      '  title: "Vendor SLA check"',
      "---",
      "",
      "List uptime target, response SLA, service credits, and termination clauses.",
    ].join("\n"));
    await modal.getByRole("button", { name: "Import & turn on" }).click();
    await expect(modal.locator(".cp-picker-import-ok")).toContainText('Imported and turned on "Vendor SLA check".');
    await expect(modal.locator(".cp-picker-count")).toContainText("2 skills active");

    await modal.getByRole("button", { name: "Done", exact: true }).click();
    await expect(modal).toHaveCount(0);

    await expect(prefRegion.getByRole("list", { name: "Active agent skills" })).toContainText("Contract risk brief");
    await expect(prefRegion.getByRole("list", { name: "Active agent skills" })).toContainText("Vendor SLA check");

    await page.getByRole("button", { name: "Keep this identity and continue" }).click();
    await expect(page.getByRole("heading", { name: "Speech-to-text model" })).toBeVisible();
    expect((await call<{ name: string }>("copilot.agent.get")).name).toBe("Atlas Prime");
  } finally {
    await server.stop();
    await stub.close();
  }
});

test("Track B personal onboarding (#/onboarding), raster PNG avatar upload, BP70 model-free onboarding, and Directory Settings name-edit lock", async ({ page, browser }) => {
  test.setTimeout(180_000);
  const server = await freshServer(`${CORE},files,drive,office,features,models,copilot`);
  const memberCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const memberPage = await memberCtx.newPage();
  try {
    const adminCall = capabilityCaller(page, server.origin);

    // Admin sets up workspace without configuring any AI model (BP70 model-free mode) and invites Bob.
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "A model that works" })).toBeVisible({ timeout: 30_000 });
    const invite = await adminCall<{ link: string }>("organization.invitation.create", {
      email: "bob@example.com",
      link: true,
    });

    // Bob creates his account and navigates to Track B Personal Onboarding (#/onboarding).
    await memberPage.goto(invite.link, { waitUntil: "domcontentloaded" });
    await memberPage.getByLabel("Your name").fill("Bob Initial");
    const usePassword = memberPage.getByRole("button", { name: "Use a password instead" });
    if (await usePassword.isVisible()) await usePassword.click();
    await memberPage.getByLabel("Create a password").fill(MEMBER_PASSWORD);
    await memberPage.getByLabel("Confirm", { exact: true }).fill(MEMBER_PASSWORD);
    await memberPage.getByRole("button", { name: "Create account" }).click();
    await expect(memberPage.getByRole("heading", { name: "Welcome, Bob Initial" })).toBeVisible({ timeout: 20_000 });
    await expect(memberPage.getByText(/^Your preferences ·/)).toHaveCount(0);

    await memberPage.goto(`${server.origin}/#/onboarding`, { waitUntil: "domcontentloaded" });
    await expect(memberPage.getByRole("heading", { name: "Set up your profile" })).toBeVisible();
    const obRail = memberPage.getByRole("navigation", { name: "Personal onboarding steps" });
    await expect(obRail).toContainText("Your profile");
    await expect(obRail).not.toContainText("Meet your agent");
    await expect(obRail).toContainText("Work & skills");

    // P1 Profile: upload a valid PNG raster avatar and edit display name.
    await memberPage.locator('input[type="file"][aria-label="Upload photo"]').setInputFiles({
      name: "bob-avatar.png",
      mimeType: "image/png",
      buffer: makeSolidPng(24, 24),
    });
    await expect(memberPage.getByRole("status")).toContainText("Profile updated");
    const previewImg = memberPage.locator(".ob-avatar-preview img.avatar");
    await expect(previewImg).toBeVisible();
    await expect.poll(async () => previewImg.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth > 0)).toBe(true);

    await memberPage.getByLabel("Display name").fill("Bob Builder");
    await memberPage.getByRole("button", { name: "Continue", exact: true }).click();

    // With no model, the profile goes straight to workspace entry.
    await expect(memberPage.getByRole("heading", { name: "You're ready to get started" })).toBeVisible();
    const memberCall = capabilityCaller(memberPage, server.origin);
    const first = await memberCall<LocalizationPreferencesView>("localization.preferences.get");
    expect(first.preferences.uiLocale.own).toBeUndefined();
    expect(first.preferences.formatLocale.own).toBeUndefined();
    expect(first.preferences.timeZone.own).toBeUndefined();
    await memberPage.getByRole("button", { name: "Enter workspace", exact: true }).click();
    await expect(memberPage).toHaveURL(`${server.origin}/#/`);

    // Header & AccountPanel display updated name and uploaded raster avatar.
    const accountTrigger = memberPage.getByRole("button", { name: /^Account: Bob Builder/ });
    await expect(accountTrigger).toBeVisible({ timeout: 20_000 });
    const headerAvatar = accountTrigger.locator("img.avatar");
    await expect(headerAvatar).toHaveAttribute("src", /\/workspace-api\/identity\/avatar\//);
    await expect.poll(async () => headerAvatar.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth > 0)).toBe(true);

    await accountTrigger.click();
    const accountPanel = memberPage.locator(".account-panel");
    await expect(accountPanel).toContainText("Bob Builder");
    await expect(accountPanel.locator(".account-person img.avatar")).toBeVisible();
    await expect(accountPanel.getByRole("link", { name: "First-time setup", exact: true })).toHaveCount(0);

    // Admin locks identity.memberCanEditName = false in Directory Settings.
    await page.goto(`${server.origin}/#/admin/p/organization.directorySettings`, { waitUntil: "domcontentloaded" });
    const allowNameEdit = page.getByLabel("Allow members to edit their display name");
    await expect(allowNameEdit).toBeChecked();
    await allowNameEdit.uncheck();
    await expect(page.getByRole("region", { name: "Account identity editing" }).getByRole("status")).toContainText("Saved");

    // Member sees organization-managed lock badge and disabled display name input in both settings and #/onboarding.
    await memberPage.reload({ waitUntil: "domcontentloaded" });
    await openAccountSettings(memberPage);
    const editRegion = memberPage.getByRole("region", { name: "Edit profile" });
    await expect(editRegion.getByLabel("Display name")).toBeDisabled();
    await expect(editRegion).toContainText("Managed by your organization");

    await memberPage.goto(`${server.origin}/#/onboarding?step=profile`, { waitUntil: "domcontentloaded" });
    await expect(memberPage.getByLabel("Display name")).toBeDisabled();
    await expect(memberPage.locator(".ob-lock-badge")).toContainText("Managed by your organization");
    await memberPage.goto(server.origin + "/#/settings");
    await memberPage.getByLabel("Interface language").click();
    const chooser = memberPage.getByRole("dialog", { name: "Choose a language" });
    await chooser.getByRole("button", { name: "简体中文" }).click();
    await chooser.getByRole("button", { name: "Save" }).click();
    await memberPage.getByRole("button", { name: "Save", exact: true }).click();
    await expect(memberPage.getByRole("heading", { name: "语言和地区" })).toBeVisible();
    const second = await memberCall<LocalizationPreferencesView>("localization.preferences.get");
    expect(second.preferences.uiLocale.own).toBe("zh-CN");
    // Nobody chose a region here, so dates and numbers follow the language, and nothing is saved for it.
    expect(second.preferences.formatLocale).toEqual({ ...first.preferences.formatLocale, value: "zh-CN" });
    expect(second.preferences.timeZone).toEqual(first.preferences.timeZone);
    const admin = await adminCall<LocalizationPreferencesView>("localization.preferences.get");
    expect(admin.context.uiLocale).toBe("en-US");
  } finally {
    await memberCtx.close();
    await server.stop();
  }
});

test("CSV bulk import and one-time account activation via 8-character code and direct #/activate/<token> link", async ({ page, browser }) => {
  test.setTimeout(180_000);
  const server = await freshServer(`${CORE},files,drive,office,features`);
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await skipStarterPack(page);
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();

    // 1. Admin runs Bulk CSV Import for two employees and generates one-time activation codes & links.
    await page.goto(`${server.origin}/#/admin/p/organization.csvImport`, { waitUntil: "domcontentloaded" });
    const csvContent = [
      "email,name,role,status,title,department,groups,employee_id,cost_center",
      "carol@example.com,Carol Lin,member,active,Lead Analyst,/Finance,Finance,EMP-42,CC-FIN",
      "dave@example.com,Dave Park,member,active,Operations Lead,/Ops,Ops,EMP-43,CC-OPS",
    ].join("\n");
    await page.getByLabel("CSV content").fill(csvContent);
    await page.getByRole("button", { name: "Preview import (dry run)" }).click();
    await expect(page.getByRole("status")).toContainText("2 to create");
    await page.getByRole("button", { name: "Apply 2 changes", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Import applied" })).toBeVisible();

    const activationCard = page.getByRole("region", { name: "Activate newly imported members" });
    await expect(activationCard).toBeVisible();
    await activationCard.getByLabel("Require employee ID check during activation").check();
    await activationCard.getByRole("button", { name: "Generate one-time activation links & codes" }).click();
    await expect(activationCard.getByRole("alert")).toContainText("Shown once only");

    const table = activationCard.getByRole("table", { name: "Activate newly imported members" });
    const carolRow = table.locator("tbody tr", { hasText: "carol@example.com" });
    const daveRow = table.locator("tbody tr", { hasText: "dave@example.com" });
    const carolCode = (await carolRow.locator("td").nth(2).innerText()).trim();
    const daveLink = (await daveRow.locator("td").nth(3).innerText()).trim();
    expect(carolCode).toMatch(/^[A-Z0-9]{8}$/);
    expect(daveLink).toContain("#/activate/");

    // 2. Carol opens "Activate a new account" on Sign-in, enters her email + 8-character code + Employee ID, sets a password, lands in #/onboarding, and signs back in cleanly.
    const carolCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const carolPage = await carolCtx.newPage();
    try {
      await carolPage.goto(`${server.origin}/#/`, { waitUntil: "domcontentloaded" });
      await carolPage.getByRole("button", { name: "Activate a new account" }).click();
      await expect(carolPage.getByRole("heading", { name: "Activate your account" })).toBeVisible();
      await carolPage.getByLabel("Email").fill("carol@example.com");
      await carolPage.getByLabel("Activation code").fill(carolCode);
      await carolPage.getByRole("button", { name: "Next", exact: true }).click();

      await expect(carolPage.getByRole("heading", { name: "Activate Analytical Engines account" })).toBeVisible();
      await carolPage.getByLabel("Employee ID").fill("EMP-42");
      const carolUsePwd = carolPage.getByRole("button", { name: "Use a password instead" });
      if (await carolUsePwd.isVisible()) await carolUsePwd.click();
      await carolPage.getByLabel("Create a password").fill(MEMBER_PASSWORD);
      await carolPage.getByLabel("Confirm", { exact: true }).fill(MEMBER_PASSWORD);
      await carolPage.getByRole("button", { name: "Activate account" }).click();

      await expect(carolPage).toHaveURL(`${server.origin}/#/onboarding`, { timeout: 20_000 });
      await expect(carolPage.getByRole("heading", { name: "Set up your profile" })).toBeVisible();
      await carolPage.getByRole("button", { name: "Skip for now" }).click();
      await expect(carolPage.getByRole("button", { name: /^Account: Carol Lin/ })).toBeVisible({ timeout: 20_000 });

      // Sign out and sign back in with the newly set password.
      await carolPage.getByRole("button", { name: /^Account: Carol Lin/ }).click();
      await carolPage.getByRole("button", { name: "Sign out", exact: true }).click();
      await expect(carolPage.getByRole("heading", { name: "Sign in" })).toBeVisible({ timeout: 20_000 });
      await carolPage.getByLabel("Email").fill("carol@example.com");
      await carolPage.getByRole("button", { name: "Next", exact: true }).click();
      await expect(carolPage.getByRole("heading", { name: "Welcome", exact: true })).toBeVisible({ timeout: 20_000 });
      const enterPwdBtn = carolPage.getByRole("button", { name: "Enter your password" });
      if (await enterPwdBtn.isVisible()) await enterPwdBtn.click();
      await carolPage.getByLabel("Enter your password").fill(MEMBER_PASSWORD);
      await carolPage.getByRole("button", { name: "Next", exact: true }).click();
      await expect(carolPage.getByRole("button", { name: /^Account: Carol Lin/ })).toBeVisible({ timeout: 20_000 });
    } finally {
      await carolCtx.close();
    }

    // 3. Dave opens his one-time #/activate/<token> link directly, strips token from URL, completes activation, and lands in #/onboarding.
    const daveCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const davePage = await daveCtx.newPage();
    try {
      await davePage.goto(daveLink, { waitUntil: "domcontentloaded" });
      await expect(davePage.getByRole("heading", { name: "Activate Analytical Engines account" })).toBeVisible({ timeout: 20_000 });
      expect(davePage.url()).not.toContain("#/activate/");
      await davePage.getByLabel("Employee ID").fill("EMP-43");
      const daveUsePwd = davePage.getByRole("button", { name: "Use a password instead" });
      if (await daveUsePwd.isVisible()) await daveUsePwd.click();
      await davePage.getByLabel("Create a password").fill(MEMBER_PASSWORD);
      await davePage.getByLabel("Confirm", { exact: true }).fill(MEMBER_PASSWORD);
      await davePage.getByRole("button", { name: "Activate account" }).click();

      await expect(davePage).toHaveURL(`${server.origin}/#/onboarding`, { timeout: 20_000 });
      await expect(davePage.getByRole("heading", { name: "Set up your profile" })).toBeVisible();
    } finally {
      await daveCtx.close();
    }
  } finally {
    await server.stop();
  }
});

test("Admin Users & CSV onboarding UX: mail-aware invitations, link regeneration, per-member activation/revocation, batch activation from Users, and mobile layout", async ({ page, browser }) => {
  test.setTimeout(180_000);
  const server = await freshServer(`${CORE},files,drive,office,features`);
  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await skipStarterPack(page);
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();

    // 1. Admin › Directory › Users: mail-aware invite dialog + link regeneration invalidates prior link.
    await page.goto(`${server.origin}/#/admin/p/organization.users`, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("table", { name: "Users" })).toBeVisible();

    await page.getByRole("button", { name: "Invite new user" }).click();
    const inviteDialog = page.getByRole("dialog", { name: "Invite new user" });
    await inviteDialog.getByLabel("Email", { exact: true }).fill("erin@example.com");
    const linkToggle = inviteDialog.getByRole("checkbox", { name: "Create a link to share instead of sending an email" });
    await expect(linkToggle).toBeChecked();
    await expect(inviteDialog).toContainText("Set up workspace mail to send invitations automatically.");
    await expect(inviteDialog.getByRole("link", { name: "Workspace mail" })).toHaveAttribute("href", "#/admin/p/outbound.settings");
    await linkToggle.uncheck();
    await expect(inviteDialog.getByRole("alert")).toContainText("Select “Create a link to share” or set up email delivery first.");
    await expect(inviteDialog.getByRole("alert").getByRole("link", { name: "Workspace mail" })).toHaveAttribute("href", "#/admin/p/outbound.settings");
    await linkToggle.check();
    await inviteDialog.getByRole("button", { name: "Create link" }).click();

    const firstShown = page.getByRole("dialog", { name: "Share this invitation link" });
    const firstLink = await firstShown.getByLabel("Link", { exact: true }).inputValue();
    expect(firstLink).toContain("#/join/");
    await expect(firstShown.getByRole("button", { name: "Copy link" })).toBeVisible();
    await expect(firstShown.getByRole("button", { name: "Copy message" })).toBeVisible();
    await firstShown.getByRole("button", { name: "Done" }).click();

    const invRow = page.getByRole("table", { name: "Invitations" }).getByRole("row", { name: /erin@example\.com/ });
    await expect(invRow).toBeVisible();
    await invRow.getByRole("button", { name: "New link" }).click();
    const renewedShown = page.getByRole("dialog", { name: "Share this invitation link" });
    const renewedLink = await renewedShown.getByLabel("Link", { exact: true }).inputValue();
    expect(renewedLink).toContain("#/join/");
    expect(renewedLink).not.toBe(firstLink);
    await renewedShown.getByRole("button", { name: "Done" }).click();

    // Old link is rejected; renewed link opens the join form cleanly.
    const erinCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const erinPage = await erinCtx.newPage();
    try {
      await erinPage.goto(firstLink, { waitUntil: "domcontentloaded" });
      await expect(erinPage.getByRole("heading", { name: "This link doesn't work" })).toBeVisible();
      await erinPage.goto(renewedLink, { waitUntil: "domcontentloaded" });
      await expect(erinPage.getByRole("heading", { name: /^Join / })).toBeVisible();
    } finally {
      await erinCtx.close();
    }

    // 2. Bulk CSV import with mixed employee_id rows + template download button + partial employee_id warning.
    await page.goto(`${server.origin}/#/admin/p/organization.csvImport`, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Download template CSV" })).toBeVisible();
    const mixedCsv = [
      "email,name,role,status,title,department,employee_id",
      "fiona@example.com,Fiona Wu,member,active,Analyst,/Finance,EMP-77",
      "george@example.com,George Li,member,active,Designer,/Design,",
    ].join("\n");
    await page.getByLabel("CSV content", { exact: true }).fill(mixedCsv);
    await page.getByRole("button", { name: "Preview import (dry run)" }).click();
    await expect(page.getByRole("status")).toContainText("2 to create");
    await page.getByRole("button", { name: "Apply 2 changes", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Import applied" })).toBeVisible();
    await expect(page.getByRole("status")).toContainText("Processed 2 rows. 2 created, 0 updated, 0 suspended, 0 reactivated, 0 errors.");

    const csvActivationCard = page.getByRole("region", { name: "Activate newly imported members" });
    await csvActivationCard.getByLabel("Require employee ID check during activation").check();
    await expect(csvActivationCard).toContainText("Of the 2 members selected, 1 has no employee ID.");
    await expect(csvActivationCard).toContainText("Set up outbound mail to send activation emails automatically.");
    await expect(csvActivationCard).toContainText("You can reissue or revoke activation codes later on the Users page.");
    await expect(csvActivationCard.getByLabel("Send activation emails automatically (when mail is configured)")).toBeDisabled();

    // 3. Navigate away to Users WITHOUT generating codes on CSV page: Users shows Pending activation banner, badges, search, single-user issue/revoke, and batch issue.
    await page.getByRole("link", { name: "Directory › Users" }).click();
    const pendingBanner = page.getByRole("region", { name: "Accounts pending activation" });
    await expect(pendingBanner).toContainText("2 members haven't activated their accounts yet");

    const usersTable = page.getByRole("table", { name: "Users" });
    const fionaRow = usersTable.getByRole("row", { name: /Fiona Wu/ });
    const georgeRow = usersTable.getByRole("row", { name: /George Li/ });
    await expect(fionaRow).toContainText("Pending activation");
    await expect(fionaRow).toContainText("No code issued");
    await expect(georgeRow).toContainText("Pending activation");

    // Search narrows cleanly by employee ID and name.
    const searchInput = page.getByLabel("Filter users by name or email");
    await searchInput.fill("EMP-77");
    await expect(fionaRow).toBeVisible();
    await expect(georgeRow).toHaveCount(0);
    await searchInput.fill("");
    await expect(georgeRow).toBeVisible();

    // Issue, revoke, and reissue Fiona's activation code directly from Users.
    await fionaRow.getByRole("button", { name: "Activation code" }).click();
    let fionaDialog = page.getByRole("dialog", { name: "Activation code for Fiona Wu" });
    await expect(fionaDialog.getByLabel("Require employee ID check during activation")).toBeEnabled();
    await fionaDialog.getByLabel("Activation link & code validity").selectOption("24");
    await fionaDialog.getByRole("button", { name: "Generate activation code" }).click();
    const revokedLink = await fionaDialog.getByLabel("Activation link", { exact: true }).inputValue();
    expect(revokedLink).toContain("#/activate/");
    await expect(fionaDialog.getByRole("button", { name: "Copy message" })).toBeVisible();
    await fionaDialog.getByRole("button", { name: "Done" }).click();
    await expect(fionaRow).toContainText("Code expires");

    await fionaRow.getByRole("button", { name: "Activation code" }).click();
    fionaDialog = page.getByRole("dialog", { name: "Activation code for Fiona Wu" });
    await expect(fionaDialog).toContainText("1 pending activation code");
    await fionaDialog.getByRole("button", { name: "Revoke" }).click();
    await expect(fionaDialog).not.toContainText("1 pending activation code");
    await fionaDialog.getByRole("button", { name: "Generate activation code" }).click();
    const fionaFreshLink = await fionaDialog.getByLabel("Activation link", { exact: true }).inputValue();
    await fionaDialog.getByRole("button", { name: "Done" }).click();

    // Fiona's revoked link fails; her fresh link activates cleanly.
    const fionaCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const fionaPage = await fionaCtx.newPage();
    try {
      await fionaPage.goto(revokedLink, { waitUntil: "domcontentloaded" });
      await expect(fionaPage.getByRole("alert")).toBeVisible();

      await fionaPage.goto(fionaFreshLink, { waitUntil: "domcontentloaded" });
      await expect(fionaPage.getByRole("heading", { name: "Activate Analytical Engines account" })).toBeVisible({ timeout: 20_000 });
      const usePwd = fionaPage.getByRole("button", { name: "Use a password instead" });
      if (await usePwd.isVisible()) await usePwd.click();
      await fionaPage.getByLabel("Create a password").fill(MEMBER_PASSWORD);
      await fionaPage.getByLabel("Confirm", { exact: true }).fill(MEMBER_PASSWORD);
      await fionaPage.getByRole("button", { name: "Activate account" }).click();
      await expect(fionaPage).toHaveURL(`${server.origin}/#/onboarding`, { timeout: 20_000 });
    } finally {
      await fionaCtx.close();
    }

    // Reload Users: Fiona is now Active with Recovery link; George remains pending and can be batch-issued from the banner.
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(pendingBanner).toContainText("1 member hasn't activated their account yet");
    await expect(fionaRow).toContainText("Active");
    await fionaRow.getByRole("button", { name: /More actions for/ }).click();
    await expect(page.getByRole("menuitem", { name: "Recovery link" })).toBeVisible();
    await page.keyboard.press("Escape");

    await pendingBanner.getByRole("button", { name: "Issue activation codes" }).click();
    const batchDialog = page.getByRole("dialog", { name: "Issue activation codes" });
    await expect(batchDialog.getByLabel("Require employee ID check during activation")).toBeDisabled();
    await expect(batchDialog).toContainText("1 member who has not activated their account");
    await batchDialog.getByRole("button", { name: "Generate for 1 member", exact: true }).click();
    await expect(batchDialog.getByRole("button", { name: "Download one-time distribution CSV" })).toBeVisible();
    await batchDialog.getByRole("button", { name: "Done" }).click();

    // 4. Mobile 390x844 viewport check: zero horizontal overflow on Users & Bulk CSV import.
    await page.setViewportSize({ width: 390, height: 844 });
    for (const route of ["#/admin/p/organization.users", "#/admin/p/organization.csvImport"]) {
      await page.goto(`${server.origin}/${route}`, { waitUntil: "domcontentloaded" });
      await expect(page.locator(".ad-main h1")).toBeVisible();
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      expect(overflow).toBeLessThanOrEqual(2);
    }
  } finally {
    await server.stop();
  }
});

test("BP70: rehearse Northstar decisions, start in a separate organization and reinstall a bilingual pack", async ({ page }, info) => {
  test.setTimeout(210_000);
  const server = await freshServer(`${CORE},files,drive,office,exchange,covers,features,approvals,automation`, "embedded");
  try {
    const call = capabilityCaller(page, server.origin);
    const packPage = `${server.origin}/#/admin/p/organization.starterPacks`;
    const northstar = async () => {
      const { packs } = await call<{ packs: { id: string; applied?: AppliedStarterPack }[] }>("organization.starterpack.list");
      return packs.find(pack => pack.id === "simulated-company")?.applied;
    };
    await page.goto(server.link);
    await makeAdministrator(page);
    const files = () => call<{ id: string; name: string }[]>("drive.file.list");
    await page.getByRole("button", { name: "Customize starter pack" }).click({ timeout: 30_000 });
    const original = await files();
    await page.getByText("View selected items", { exact: true }).click();
    await expect(page.locator(".og-sp-contents .og-sp-page")).toHaveCount(3);
    await expect(page.locator(".og-sp-contents details, .og-review, .og-demo-work")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Try a case" })).toHaveCount(0);
    expect(await northstar()).toBeUndefined();
    expect(await files()).toEqual(original);
    const checkFiles = async (pack: AppliedStarterPack, language: "en" | "zh") => {
      const [memo, , presentation] = pack.resources.sampleFileIds;
      const read = (id: string) => call<string>("drive.file.read", { id });
      const doc = JSON.parse(await read(memo));
      expect(doc.body.tables).toHaveLength(1);
      expect(doc.body.dataStream).toContain(language === "zh" ? "暂缓开具" : "Hold the October invoice");
      const deck = JSON.parse(await read(presentation));
      expect(deck.slideOrder).toHaveLength(6);
      for (const id of deck.slideOrder) expect(deck.slides[id].speakerNotes.length).toBeGreaterThan(20);
    };
    const apply = page.getByRole("button", { name: "Apply starter pack", exact: true });
    await apply.click();
    const readyFiles = page.getByRole("group", { name: "Your review files are ready in My Drive" });
    await expect(readyFiles.getByRole("link")).toHaveCount(3, { timeout: 35_000 });
    await expect(page.locator(".og-review")).toHaveCount(0);
    await info.attach("setup-files", { body: await readyFiles.screenshot(), contentType: "image/png" });
    const originalPack = await northstar();
    const afterSetup = await files();
    await page.getByRole("button", { name: "Next", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();
    await page.goto(packPage);
    await expect(page.getByText("Current organization · Analytical Engines")).toBeVisible();
    await page.getByRole("button", { name: "Try a case" }).click();
    const demo = page.getByRole("region", { name: /Northstar Meridian · Decision inbox/ });
    await expect(demo).toContainText("Globex Renewal Addendum");
    await demo.getByRole("button", { name: "Invoice October" }).click();
    await expect(demo).toContainText("Hold for review");
    await expect(demo).toContainText("13,750");
    await demo.getByRole("button", { name: "Next case" }).click();
    await expect(demo).toContainText("INC-4001");
    await demo.getByRole("button", { name: "Start over" }).click();
    await expect(demo).not.toContainText("13,750");
    await page.getByRole("button", { name: "Hide cases" }).click();
    const review = page.getByRole("region", { name: "Should Globex pay in October?" });
    await review.getByRole("button", { name: "300 seats" }).click();
    await expect(review).toContainText("16,500");
    const packLanguage = page.getByLabel("Pack language");
    await packLanguage.selectOption("fr-FR");
    await expect(page.getByRole("region", { name: /Globex doit-elle payer en octobre/ })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
    expect(await northstar()).toEqual(originalPack);
    expect(await files()).toEqual(afterSetup);
    await packLanguage.selectOption("en-US");
    await expect(review).toContainText("16,500");
    await page.getByRole("button", { name: "Start in a new organization" }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Name").fill("Northstar Lab");
    await dialog.getByRole("button", { name: "Create and switch" }).click();
    await expect(page.getByText("Current organization · Northstar Lab")).toBeVisible({ timeout: 15_000 });
    expect(await northstar()).toBeUndefined();
    await page.getByRole("group", { name: "Filter starter packs by category" })
      .getByRole("button", { name: "Finance & Legal", exact: true }).click();
    await page.getByLabel("Search starter packs").fill("expense");
    await expect(page.getByRole("list", { name: "Available starter packs" }).getByRole("listitem"))
      .toHaveCount(1);
    await expect(page.getByRole("list", { name: "Available starter packs" })).toContainText("Finance, Expense & Compliance");
    await page.getByRole("button", { name: "Try a case" }).click();
    await demo.getByRole("button", { name: "Hold for review" }).click();
    await expect(demo).toContainText("Matches the case review");
    await info.attach("decision-inbox", { body: await demo.screenshot(), contentType: "image/png" });
    await page.getByLabel("Pack language").selectOption("zh-CN");
    await page.getByRole("button", { name: "Preview Northstar pack" }).click();
    await expect(page.getByRole("region", { name: "北辰经纬全功能模拟企业" })).toContainText("第四季度续约预测表");
    await apply.click();
    const installed = page.getByRole("region", { name: "Applied starter packs" });
    await expect(installed).toBeVisible({ timeout: 30_000 });
    const first = (await northstar())!;
    await checkFiles(first, "zh");
    const translated = page.getByRole("region", { name: "10 月，该向 Globex 开票吗？" });
    await expect(translated.getByRole("link")).toHaveCount(3);
    for (const [index, id] of first.resources.sampleFileIds.entries()) {
      const link = translated.getByRole("link").nth(index);
      await expect(link).toHaveAttribute("href", `#/file/${id}`);
      const popup = page.waitForEvent("popup");
      await link.click();
      const editor = await popup;
      await editor.setViewportSize({ width: 1440, height: 990 });
      await expect(editor.locator(".univer-host canvas:visible").first()).toBeVisible({ timeout: 25_000 });
      await editor.close();
    }
    const sheet = first.resources.sampleFileIds[1];
    const totals = () => call<{ values: number[][] }>("office.sheet.read", { id: sheet, range: "F11:H11" });
    expect((await totals()).values[0]).toEqual([220000, 206250, 13750]);
    await call("office.sheet.write", { id: sheet, cell: "B3", rows: [[300]] });
    expect((await totals()).values[0]).toEqual([228250, 211750, 16500]);
    expect(first.resources.departmentIds).toHaveLength(4);
    expect(first.resources.approvalTemplateIds).toHaveLength(2);
    expect(first.resources.sampleFileIds).toHaveLength(3);
    expect((await files()).map(file => file.name)).toContain("第四季度续约预测表");
    const userFile = await call<{ id: string }>("office.document.create", { kind: "doc", name: "Keep me", text: "My notes" });
    const remove = installed.getByRole("button", { name: "Remove starter pack" });
    await remove.click();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(installed).toBeVisible();
    await remove.click();
    await dialog.getByRole("button", { name: "Remove starter pack" }).click();
    await expect(installed).toHaveCount(0);
    expect((await files()).map(file => file.id)).toContain(userFile.id);
    await page.getByLabel("Pack language").selectOption("en-US");
    await apply.click();
    await expect(installed).toBeVisible({ timeout: 30_000 });
    const second = (await northstar())!;
    await checkFiles(second, "en");
    expect(second.resources.departmentIds).toHaveLength(4);
    expect(second.resources.approvalTemplateIds).toHaveLength(2);
    expect((await files()).map(file => file.name)).toContain("Q4 renewal forecast");
    const { preferences } = await call<{ preferences: { uiLocale: { version: number } } }>("localization.preferences.get");
    await call("localization.preferences.update", { changes: { uiLocale: { value: "zh-CN", expectedVersion: preferences.uiLocale.version } } });
    await page.reload();
    const language = page.getByLabel("启动包语言");
    await expect(language).toHaveValue("en-US");
    await language.selectOption("zh-CN");
    const chineseReview = page.getByRole("region", { name: "10 月，该向 Globex 开票吗？" });
    await expect(chineseReview).toBeVisible();
    await language.selectOption("en-US");
    await expect(review).toBeVisible();
    await language.selectOption("zh-CN");
    await page.getByRole("button", { name: "开始演练" }).click();
    const chinese = page.getByRole("region", { name: "北辰经纬 · 决策收件箱" });
    await chinese.getByRole("button", { name: "暂缓开票并核实" }).click();
    await expect(chinese).toContainText("与案例复核结果一致");
    expect((await files()).map(file => file.name)).toContain("Q4 renewal forecast");
    await info.attach("decision-inbox-chinese", { body: await chinese.screenshot(), contentType: "image/png" });
    for (const theme of ["dark", "light"]) {
      await page.evaluate(theme => { document.documentElement.dataset.theme = theme; }, theme);
      for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: 900 });
        await expect.poll(() => chinese.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
        await expect.poll(() => chineseReview.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
        await info.attach(`review-${theme}-${width}`, { body: await chineseReview.screenshot(), contentType: "image/png" });
      }
    }
    await chinese.getByRole("combobox", { name: "选择案例" }).selectOption({ label: "住宿报销" });
    await chinese.getByRole("button", { name: "标记并交财务稽核" }).click();
    await expect(chinese).toContainText("420 美元");
    await page.setViewportSize({ width: 1440, height: 900 });
    const switcher = page.locator(".ad-org");
    await switcher.locator("summary").click();
    await switcher.getByRole("button", { name: /Analytical Engines/ }).click();
    await expect(switcher.locator("summary")).toContainText("Analytical Engines");
    expect(await northstar()).toEqual(originalPack);
    expect(await files()).toEqual(afterSetup);
  } finally {
    await server.stop();
  }
});

test("BP70: continue with an installed case while its first preview is still pending", async ({ page }) => {
  test.setTimeout(90_000);
  const server = await freshServer(`${CORE},files,drive,office,exchange,covers,features,approvals,automation`, "embedded", { WORKSPACE_COVERS_URL: "" });
  try {
    await page.route("**/workspace-api/server", async route => {
      const response = await route.fetch();
      const status = await response.json();
      status.modules.covers = { ready: true };
      await route.fulfill({ response, json: status });
    });
    await page.goto(server.link);
    await makeAdministrator(page);
    await expect(page.getByRole("button", { name: "Apply starter pack" })).toBeVisible({ timeout: 30_000 });
    const readyFiles = page.getByRole("group", { name: "Your review files are ready in My Drive" });
    const pending = page.waitForRequest("**/workspace-api/files/*/cover");
    await page.route("**/workspace-api/files/*/cover", async route => {
      await readyFiles.getByRole("link").first().waitFor();
      await route.abort();
    }, { times: 1 });
    await page.getByRole("button", { name: "Apply starter pack", exact: true }).click();
    await pending;
    await expect(page.getByRole("button", { name: "Preparing preview 1 of 6…" })).toBeDisabled();
    await page.getByRole("button", { name: "Continue now" }).click();
    await expect(readyFiles.getByRole("link")).toHaveCount(3);
    await expect(page.locator(".og-review")).toHaveCount(0);
  } finally {
    await server.stop();
  }
});

test("BP70: Drive activity opens sample mentions in the memo and spreadsheet with Projects off", async ({ page }, info) => {
  test.setTimeout(180_000);
  const server = await freshServer(SAMPLE_TEAM_MODULES, "embedded");
  try {
    await page.goto(server.link);
    await makeAdministrator(page);
    await page.getByRole("combobox", { name: "Industry example" }).selectOption("small-team");
    const call = capabilityCaller(page, server.origin);
    await call("admin.featureSuites.set", { suiteId: "projects.core", enabled: false });
    await page.getByRole("button", { name: "Open sample workspace" }).click();
    await expect(page).toHaveURL(/#\/chat\/c\//, { timeout: 90_000 });
    const { packs } = await call<{ packs: { id: string; applied?: AppliedStarterPack }[] }>("organization.starterpack.list");
    const { resources } = packs.find(pack => pack.id === "small-team")!.applied!;
    expect(resources.team!.projectId).toBeUndefined();
    const pack = STARTER_PACKS.find(pack => pack.id === "small-team")!;
    const story = starterTeamScenario(pack, "en-US");
    const activity = async () => (await call<{ notifications: { id: string; link: string }[] }>(
      "notifications.notification.list", { sources: [{ app: "office", category: "mention" }] },
    )).notifications;
    await expect.poll(async () => (await activity()).length, { timeout: 30_000 }).toBe(story.comments.length);
    const notices = await activity();
    await page.goto(server.origin + "/#/activity");
    for (const kind of ["doc", "sheet"] as const) {
      const id = resources.sampleFileIds[pack.samples.findIndex(sample => sample.kind === kind)];
      const note = story.comments.find(comment => comment.kind === kind)!;
      const { threads } = await call<{ threads: { threadId: string; comments: { text: string; author: { id: string } }[] }[] }>(
        "office.comment.list", { id },
      );
      const thread = threads.find(row => row.comments[0].text.endsWith(note.text))!;
      expect(thread.comments[0].author.id).toBe(resources.team!.memberIds[note.speaker]);
      const notice = notices.find(row => row.link === `/#/file/${id}?commentId=${thread.threadId}`)!;
      const link = page.locator(`[data-notice="${notice.id}"] a.nt-stream-link`);
      await expect(link).toBeVisible({ timeout: 20_000 });
      if (kind === "doc") await info.attach("sample-drive-mentions", { body: await page.screenshot(), contentType: "image/png" });
      const popup = page.waitForEvent("popup");
      await link.click();
      const editor = await popup;
      await expect(editor).toHaveURL(server.origin + notice.link);
      const comment = editor.locator('[id^="PANEL-"], [id^="CELL-"]').filter({ hasText: note.text }).filter({ visible: true });
      await expect(comment.first()).toBeVisible({ timeout: 45_000 });
      await editor.close();
    }
    await call("organization.starterpack.remove", { packId: pack.id });
    expect(await activity()).toEqual([]);
  } finally {
    await server.stop();
  }
});

test("BP70: open a sample team in Chat, clean up and start a different industry in English", async ({ page }, info) => {
  test.setTimeout(160_000);
  const server = await freshServer(`${SAMPLE_TEAM_MODULES},models,copilot`, "embedded");
  try {
    const call = capabilityCaller(page, server.origin);
    const members = () => call<{ userId: string; name: string; email?: string; picture?: string; source: string }[]>("organization.member.list");
    const rooms = () => call<{ id: string; kind: string }[]>("chat.conversation.list");
    const messages = async (conversation: string) =>
      (await call<{ messages: { text: string; sender: { id: string } }[] }>("chat.message.list", { conversation })).messages;
    await page.goto(server.link);
    await makeAdministrator(page);
    await page.getByRole("button", { name: "Skip AI setup for now" }).click();
    const industry = page.getByRole("combobox", { name: "Industry example" });
    await expect(industry).toHaveValue("simulated-company", { timeout: 30_000 });
    const original = await members();
    const checkSeats = async (employees = 0) => {
      const seats = await call<{ activeSeats: number; byDepartment: { activeSeats: number }[] }>("organization.seats.get");
      expect(seats).toMatchObject({ limit: 0, activeSeats: employees + 1, availableSeats: null, overLimitBy: 0, roles: { members: employees } });
      expect(seats.byDepartment.reduce((sum, department) => sum + department.activeSeats, 0)).toBe(employees + 1);
      expect(await call("admin.storage.overview")).toMatchObject({ licensedSeats: employees + 1 });
    };
    await checkSeats();
    const files = () => call<{ id: string }[]>("drive.file.list");
    const before = await files();
    await call("organization.seats.update", { limit: 1 });
    const blocked = await page.request.post(server.origin + "/workspace-api/capabilities/organization.starterpack.apply", {
      headers: { origin: server.origin }, data: { packId: "simulated-company", withTeam: true },
    });
    expect(blocked.status()).toBe(409);
    expect(await members()).toEqual(original);
    expect(await files()).toEqual(before);
    await call("organization.seats.update", { limit: 0 });
    for (const viewport of [{ width: 390, height: 844 }, { width: 1440, height: 900 }]) {
      await page.setViewportSize(viewport);
      await expect(page.getByRole("button", { name: "Open sample workspace" })).toBeInViewport({ ratio: 1 });
      await expect(page.getByRole("button", { name: "Continue with Clean Slate" })).toBeInViewport({ ratio: 1 });
      // White paper extends past the crop. The bottom border must stay outside the clipped content.
      const frame = page.locator('.og-sp-quick [data-kind="doc"] .og-sp-page');
      await expect(frame).toHaveCSS("border-bottom-width", "1px");
      await expect(frame).toHaveCSS("border-bottom-style", "solid");
      await expect(frame).toHaveCSS("overflow-y", "hidden");
    }
    await expect(page.getByRole("button", { name: "Apply starter pack" })).toHaveCount(0);
    await expect(page.getByLabel("Pack language")).toHaveValue("en-US");
    for (const pack of STARTER_PACKS.filter(pack => pack.id !== "blank")) {
      await industry.selectOption(pack.id);
      const story = starterTeamScenario(pack, "en-US");
      const example = page.getByRole("region", { name: story.title, exact: true });
      await expect(example).toContainText(story.question);
      await expect(example).toContainText(story.brief);
      await expect(page.locator(".og-sp-quick .og-hint")).toContainText(`${story.people.length} employees`);
      await expect(example.locator(".og-demo-faces .avatar")).toHaveCount(5);
      if (story.people.length > 5) await expect(example.locator(".og-demo-more")).toHaveText(`+${story.people.length - 5}`);
      else await expect(example.locator(".og-demo-more")).toHaveCount(0);
      await expect(example.locator(".og-sp-caption > span")).toHaveText(pack.samples.map(file => file.title.en));
      await expect(example.locator(".og-sp-page tr")).toHaveCount(4);
      await expect(example.locator('[data-kind="slide"] .og-sp-page')).toContainText(story.title);
    }
    await industry.selectOption("manufacturing");
    await page.getByRole("button", { name: "Customize starter pack" }).click();
    await expect(page.getByRole("region", { name: "Manufacturing & Supply Chain" })).toBeVisible();
    await expect(industry).toBeFocused();
    await expect(page.getByRole("list", { name: "Available starter packs" })).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Preview Northstar pack" })).toHaveCount(0);
    await expect(industry.locator("option")).toHaveCount(15);
    const apply = page.getByRole("button", { name: "Apply starter pack", exact: true });
    for (const viewport of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
      await page.setViewportSize(viewport);
      await expect(apply).toBeInViewport({ ratio: 1 });
      await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(viewport.width);
    }
    const samples = page.getByRole("checkbox", { name: /Sample files/ });
    const teamOption = page.getByRole("checkbox", { name: /Sample team/ });
    const details = page.getByText("View selected items", { exact: true });
    const contents = page.locator(".og-sp-contents");
    await details.press("Enter");
    await expect(contents.getByRole("region", { name: "Sample file previews" })).toBeVisible();
    await expect(contents.locator(".og-sp-page")).toHaveCount(3);
    await expect(contents.locator(".og-team-message")).toHaveCount(0);
    await expect(contents.locator("details, .og-review")).toHaveCount(0);
    const approvals = page.getByRole("checkbox", { name: /Approval templates/ });
    const approvalList = contents.locator(".og-sp-included").filter({ hasText: "Approval templates" });
    await approvals.uncheck();
    await expect(approvalList).toHaveCount(0);
    await approvals.check();
    await expect(approvalList).toBeVisible();
    await expect(teamOption).not.toBeChecked();
    await teamOption.check();
    await expect(contents.locator(".og-team-message")).toHaveCount(2);
    await expect(contents.locator(".og-sp-page")).toHaveCount(3);
    await expect(page.locator(".og-sp-checks .avatar")).toHaveCount(3);
    await expect(page.locator(".og-sp-checks .og-demo-more")).toHaveText("+9");
    await expect(teamOption).toHaveAccessibleName(/12 people/);
    await expect(page.getByText(/join as members/)).toBeVisible();
    await expect(page.getByRole("button", { name: "Open sample workspace" })).toBeVisible();
    await samples.uncheck();
    await expect(contents.locator(".og-sp-page, .og-team-message, .og-review")).toHaveCount(0);
    await expect(page.locator(".og-sp-checks .avatar")).toHaveCount(0);
    await expect(teamOption).toBeDisabled();
    await expect(teamOption).not.toBeChecked();
    await samples.check();
    await expect(teamOption).not.toBeChecked();
    await industry.selectOption("small-team");
    await expect(contents.locator(".og-sp-page tr").nth(1).locator("td")).toHaveText(["Self-serve", "20", "12"]);
    await expect(contents.locator('[data-kind="doc"] .og-sp-page')).toContainText("Pilot activation");
    await page.getByLabel("Pack language").selectOption("fr-FR");
    await expect(contents.locator(".og-sp-page tr").nth(1).locator("td")).toHaveText(["Inscription autonome", "20", "12"]);
    await expect(contents.locator(".og-sp-caption > span")).toHaveText([
      "Activation des équipes pilotes · Modèle", "Activation des équipes pilotes · Décision", "Activation des équipes pilotes",
    ]);
    await page.getByLabel("Pack language").selectOption("zh-CN");
    await expect(contents.locator(".og-sp-page tr").nth(1)).toContainText("自助注册");
    await expect(contents.locator(".og-sp-caption > span")).toHaveText(["试点团队激活测算表", "试点团队激活决策书", "试点团队激活"]);
    await page.getByLabel("Pack language").selectOption("en-US");
    await industry.selectOption("finance");
    await expect(contents.locator(".og-sp-page tr").nth(1)).toContainText("Merchant");
    await expect(contents.locator("details, .og-review")).toHaveCount(0);
    await industry.selectOption("manufacturing");
    await expect(contents.locator(".og-sp-page")).toHaveCount(3);
    await expect(contents.locator("details, .og-review")).toHaveCount(0);
    await details.press("Enter");
    await expect(apply).toBeInViewport({ ratio: 1 });
    await page.getByRole("button", { name: "Back to quick start" }).click();
    await expect(industry).toHaveValue("manufacturing");
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByLabel("Pack language").selectOption("zh-CN");
    await expect(page.locator(".og-team-message").getByText("夜班能在交接前完成返工吗？", { exact: true })).toBeVisible();
    const selected = industry.locator("selectedcontent");
    if (await selected.count()) await expect(selected).toHaveText("制造业与供应链管理");
    await industry.selectOption("simulated-company");
    expect(await members()).toEqual(original);
    expect(await files()).toEqual(before);
    const status = await page.request.get(server.origin + "/workspace-api/server").then(response => response.json());
    const covers = status.modules.covers?.ready;
    if (process.env.WORKSPACE_TEST_EXPECT_COVERS === "ready") expect(covers).toBe(true);
    const prepared: string[] = [];
    page.on("response", response => {
      if (response.ok() && response.url().endsWith("/cover") && !page.url().includes("#/chat/")) prepared.push(response.url());
    });
    await page.getByRole("button", { name: "Open sample workspace" }).click();
    await page.mouse.move(2, 2);
    await expect(page).toHaveURL(/#\/chat\/c\//, { timeout: covers ? 90_000 : 35_000 });
    await expect(page.getByText("Globex 的 10 月账单能发吗？", { exact: true })).toBeVisible({ timeout: 35_000 });
    const cards = page.locator(".ch-file-links .ow-rc");
    await expect(cards).toHaveCount(3);
    await expect(page.locator(".og-share-trigger, .og-share")).toHaveCount(0);
    await expect(page.getByRole("heading", { name: /Meet your (Workspace Agent|agent)/ })).toHaveCount(0);
    if (covers) await expect(cards.locator("img.ow-rc-cover-img")).toHaveCount(3);
    await info.attach("sample-team-chat", { body: await page.screenshot(), contentType: "image/png" });
    const { packs, canStartTeam } = await call<{ packs: { id: string; applied?: AppliedStarterPack }[]; canStartTeam: boolean }>("organization.starterpack.list");
    expect(canStartTeam).toBe(false);
    const applied = packs.find(pack => pack.id === "simulated-company")!.applied!;
    if (covers) {
      const ids = [...applied.resources.sampleFileIds, ...applied.resources.policyFileIds];
      expect(ids).toHaveLength(6);
      for (const id of ids) expect(prepared).toContain(server.origin + "/workspace-api/files/" + id + "/cover");
    }
    const team = applied.resources.team!;
    expect(page.url()).toBe(server.origin + "/#/chat/c/" + team.spaceId);
    expect(team.locale).toBe("zh-CN");
    const people = (await members()).filter(member => member.source === "starter-team");
    expect(people).toHaveLength(20);
    await checkSeats(20);
    expect(people.every((person, i) => person.picture && people.findIndex(p => p.picture === person.picture) === i)).toBe(true);
    expect(people.every(person => !person.email && person.name.endsWith(" · 模拟") && team.memberIds.includes(person.userId))).toBe(true);
    // Colleagues who ask for something also write to the administrator, each in a conversation of their own.
    await expect.poll(async () => (await rooms()).map(room => room.kind).sort()).toEqual([...Array(5).fill("direct"), "group", "space", "space"]);
    const posts = await messages(team.spaceId!);
    for (const person of people) expect(posts.some(post => post.sender.id === person.userId)).toBe(true);
    for (const room of [team.groupId!, team.roomId!, ...team.directIds]) expect((await messages(room)).length).toBeGreaterThan(0);
    expect(team.eventIds).toHaveLength(18);
    for (const event of team.eventIds.slice(0, 2)) {
      const meeting = await call<{ attendees: unknown[]; attachments: { id: string }[] }>("calendar.event.get", { event });
      expect(meeting.attendees).toHaveLength(team.memberIds.length);
      expect(meeting.attachments.map(item => item.id).sort()).toEqual([...applied.resources.sampleFileIds].sort());
    }
    const project = await call<{ scheduleId: string; state: string }>("projects.project.get", { projectId: team.projectId });
    expect(project.state).toBe("active");
    expect((await call<{ items: unknown[] }>("todos.item.list", { list: project.scheduleId })).items).toHaveLength(3);
    expect(team.projectIds).toHaveLength(3);
    expect(team.requestIds).toHaveLength(4);
    const flow = await call<{ enabled: boolean; definition: { do: unknown[] } }>("automation.flow.get", { id: team.flowId });
    expect(flow.enabled).toBe(false);
    expect(flow.definition.do).toHaveLength(3);
    const duplicate = await call<AppliedStarterPack>("organization.starterpack.apply", { packId: applied.packId, withTeam: true });
    expect(duplicate.resources.team).toEqual(team);
    const denied = await page.request.post(server.origin + "/workspace-api/capabilities/organization.starterpack.apply", {
      data: { packId: "manufacturing", withTeam: true }, headers: { origin: server.origin },
    });
    expect((await denied.json()).code).toBe("forbidden");

    await page.goto(server.origin + "/#/admin/p/organization.starterPacks");
    await expect(page.getByRole("link", { name: "Team discussion" })).toHaveAttribute("href", "#/chat/c/" + team.spaceId);
    const installed = page.getByRole("region", { name: "Applied starter packs" });
    await installed.getByRole("button", { name: "Remove starter pack" }).click();
    await page.getByRole("dialog").getByRole("button", { name: "Remove starter pack" }).click();
    await expect(installed).toHaveCount(0, { timeout: 20_000 });
    expect(await members()).toEqual(original);
    await checkSeats();
    expect(await rooms()).toEqual([]);
    const inbox = await call<{ notifications: { actor?: { id: string } }[] }>("notifications.notification.list", { app: "chat" });
    expect(inbox.notifications.some(notice => notice.actor && team.memberIds.includes(notice.actor.id))).toBe(false);
    expect(await call("projects.project.get", { projectId: team.projectId })).toMatchObject({ state: "archived" });
    const next = await call<AppliedStarterPack>("organization.starterpack.apply", { packId: "manufacturing", withTeam: true, locale: "en-US" });
    const english = next.resources.team!;
    expect(english.memberIds).toHaveLength(12);
    await checkSeats(12);
    expect((await messages(english.spaceId!)).some(post => post.text === "Will the night shift clear rework?")).toBe(true);
    expect((await members()).some(person => person.name === "Maya Brooks · Demo")).toBe(true);
    await call("organization.starterpack.remove", { packId: next.packId });
    expect(await members()).toEqual(original);
  } finally {
    await server.stop();
  }
});

test("BP70: temporary logins join the installed organization and edit the same files", async ({ page, browser }) => {
  test.setTimeout(160_000);
  const server = await freshServer(`${SAMPLE_TEAM_MODULES},workbench`, "embedded");
  const first = await browser.newPage();
  const second = await browser.newPage({ locale: "zh-CN", viewport: { width: 390, height: 844 } });
  try {
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin: server.origin });
    const call = capabilityCaller(page, server.origin);
    await page.goto(server.link);
    await makeAdministrator(page);
    await page.getByRole("combobox", { name: "Industry example" }).selectOption("simulated-company");
    await page.getByRole("button", { name: "Open sample workspace" }).click();
    await page.waitForURL(/#\/chat\/c\//, { timeout: 90_000 });
    await expect(page.locator(".ch-file-links").first()).toBeVisible();
    await expect(page.locator(".og-share-trigger, .og-share")).toHaveCount(0);
    await page.goto(server.origin + "/#/admin/p/organization.starterPacks");
    await page.getByRole("button", { name: "Share demo", exact: true }).click();
    const dialog = page.getByRole("dialog", { name: "Share demo accounts" });
    await expect(dialog).toContainText("This address opens on this device only.");
    await expect(dialog).toContainText("20 sample teammates", { timeout: 90_000 });
    await expect(dialog.getByRole("listitem")).toHaveCount(20);
    const members = await call("organization.member.list");
    const { people } = starterTeamScenario(STARTER_PACKS.find(pack => pack.id === "simulated-company")!, "en-US");
    const search = dialog.getByRole("searchbox");
    const copy = async (name: string) => {
      await page.bringToFront();
      await search.fill(name);
      const button = dialog.getByRole("button", { name: "Copy login details for " + name });
      await button.hover();
      await expect(page.getByText("Copy the sign-in link, username and temporary password for " + name + ".", { exact: true })).toBeVisible();
      await button.click();
      await expect(dialog.getByRole("status")).toContainText("Login copied for " + name);
      const lines = (await page.evaluate(() => navigator.clipboard.readText())).split("\n");
      const address = lines[1].slice("Sign in at ".length);
      const username = lines[2].slice("Username: ".length);
      const password = lines[3].slice("Temporary password: ".length);
      expect(address.startsWith(server.origin + "/#/chat/c/") && address.includes(encodeURIComponent(username))).toBe(true);
      expect(password.length >= 16 && !address.includes(password)).toBe(true);
      return { address, username, password };
    };
    const signIn = async (tab: Page, index: number) => {
      const login = await copy(people[index].name);
      await tab.goto(login.address);
      const field = tab.locator('input[type="password"]');
      await expect(field).toBeVisible();
      await field.fill(login.password);
      await field.press("Enter");
      await expect(tab.locator(".ch-file-links").first()).toBeVisible({ timeout: 35_000 });
      return login;
    };
    const session = async (tab: Page) => (await (await tab.request.get(server.origin + "/workspace-api/session")).json()).principal;
    const pack = (await call<{ packs: { id: string; applied?: AppliedStarterPack }[] }>("organization.starterpack.list"))
      .packs.find(p => p.id === "simulated-company")!.applied!;
    const team = pack.resources.team!;
    const login = await signIn(first, 0);
    await signIn(second, 19);
    for (const [tab, index] of [[first, 0], [second, 19]] as const) {
      const person = await session(tab);
      expect(person.user.id).toBe(team.memberIds[index]);
      expect(person.workspace).toMatchObject({ id: pack.workspace, role: "member" });
      await expect(tab.locator(".og-share-trigger")).toHaveCount(0);
    }
    const teammate = capabilityCaller(first, server.origin);
    const message = "The revised renewal total is ready.";
    await teammate("chat.message.send", { conversation: team.spaceId, text: message });
    const messages = await call<{ messages: { text: string; sender: { id: string } }[] }>("chat.message.list", { conversation: team.spaceId });
    expect(messages.messages.some(m => m.text === message && m.sender.id === team.memberIds[0])).toBe(true);
    const sheet = pack.resources.sampleFileIds[STARTER_PACKS.find(p => p.id === pack.packId)!.samples.findIndex(s => s.kind === "sheet")];
    await teammate("office.sheet.write", { id: sheet, cell: "B3", rows: [[321]] });
    expect(await call("office.sheet.read", { id: sheet, range: "B3:B3" })).toMatchObject({ values: [[321]] });
    expect(await teammate("calendar.event.get", { event: team.eventIds[0] })).toMatchObject({ id: team.eventIds[0] });
    expect(await teammate("projects.project.get", { projectId: team.projectId })).toMatchObject({ id: team.projectId });
    expect(await call("organization.member.list")).toEqual(members);
    await page.bringToFront();
    await search.fill(people[0].name);
    await dialog.getByRole("button", { name: "Revoke access for " + people[0].name }).click();
    await dialog.getByRole("button", { name: "Revoke access", exact: true }).click();
    await expect(dialog.getByRole("status")).toContainText("Access revoked");
    expect(await session(first)).toBeNull();
    expect((await session(second)).user.id).toBe(team.memberIds[19]);
    const expired = await first.request.post(server.origin + "/workspace-api/account/sign-in/password", {
      headers: { origin: server.origin }, data: { email: login.username, password: login.password },
    });
    expect(expired.status()).toBe(401);
    await call("organization.member.update", { userId: team.memberIds[19], state: "suspended" });
    await call("organization.member.update", { userId: team.memberIds[19], state: "active" });
    expect(await session(second)).toBeNull();
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "Share demo", exact: true }).click();
    await expect(dialog.getByRole("listitem")).toHaveCount(20);
    // Reopening a link in a signed-out tab changes only the fragment.
    await second.reload();
    await expect(second.locator('input[type="email"]')).toBeVisible();
    await signIn(second, 19);
    await call("organization.starterpack.remove", { packId: pack.packId });
    expect(await session(second)).toBeNull();
  } finally {
    await first.close();
    await second.close();
    await server.stop();
  }
});

test("BP70: permanent access keeps the same member after cleanup and ends temporary sign-in", async ({ page, browser }) => {
  test.setTimeout(180_000);
  const server = await freshServer(SAMPLE_TEAM_MODULES, "embedded");
  const temporary = await browser.newPage();
  const permanent = await browser.newPage();
  try {
    const call = capabilityCaller(page, server.origin);
    await page.goto(server.link);
    await makeAdministrator(page);
    await page.getByRole("combobox", { name: "Industry example" }).selectOption("small-team");
    await page.getByRole("button", { name: "Open sample workspace" }).click();
    await page.waitForURL(/#\/chat\/c\//, { timeout: 90_000 });
    await expect(page.locator(".ch-file-links").first()).toBeVisible();
    const pack = (await call<{ packs: { id: string; applied?: AppliedStarterPack }[] }>("organization.starterpack.list"))
      .packs.find(p => p.id === "small-team")!.applied!;
    const team = pack.resources.team!;
    const [memberId, unclaimed] = team.memberIds;
    const members = () => call<{ userId: string; name: string; email?: string }[]>("organization.member.list");
    const before = await members();
    const post = (tab: Page, path: string, data: object) => tab.request.post(server.origin + "/workspace-api/account/" + path, {
      headers: { origin: server.origin }, data,
    });
    const session = async (tab: Page) => (await (await tab.request.get(server.origin + "/workspace-api/session")).json()).principal;
    const access = { workspace: pack.workspace, packId: pack.packId, spaceId: team.spaceId, memberId };
    const { issued } = await (await post(page, "sample-access", { ...access, action: "issue" })).json();
    const login = { email: issued.username, password: issued.password };
    expect((await post(temporary, "sign-in/password", login)).ok()).toBe(true);

    await page.goto(server.origin + "/#/admin/p/organization.users");
    const invite = async (id: string, email: string) => {
      const name = before.find(m => m.userId === id)!.name;
      const row = page.getByRole("row").filter({ hasText: name });
      await row.getByRole("button", { name: "Set up permanent access" }).click();
      const dialog = page.getByRole("dialog", { name: "Activation code for " + name });
      const generate = dialog.getByRole("button", { name: "Generate activation code" });
      await expect(generate).toBeDisabled();
      await dialog.getByLabel("Email", { exact: true }).fill(email);
      await generate.click();
      const link = await dialog.getByLabel("Activation link", { exact: true }).inputValue();
      await dialog.getByRole("button", { name: "Done" }).click();
      return link;
    };
    const email = "devon@example.com";
    const link = await invite(memberId, email);
    const pending = await invite(unclaimed, "pending@example.com");
    expect((await session(temporary)).user.id).toBe(memberId);
    await permanent.goto(link);
    // The initial lookup also says "Activate your account". Wait for the organization before choosing a credential.
    await expect(permanent.getByRole("heading", { name: "Activate Analytical Engines account" })).toBeVisible();
    const usePassword = permanent.getByRole("button", { name: "Use a password instead" });
    if (await usePassword.isVisible()) await usePassword.click();
    await permanent.getByLabel("Create a password").fill(MEMBER_PASSWORD);
    await permanent.getByLabel("Confirm", { exact: true }).fill(MEMBER_PASSWORD);
    await permanent.getByRole("button", { name: "Activate account" }).click();
    await expect(permanent).toHaveURL(server.origin + "/#/onboarding");
    expect((await session(permanent)).user.id).toBe(memberId);
    expect(await session(temporary)).toBeNull();
    expect((await post(temporary, "sign-in/password", login)).status()).toBe(401);
    expect((await post(page, "sample-access", { ...access, action: "revoke" })).status()).toBe(403);

    await call("organization.starterpack.remove", { packId: pack.packId });
    const remaining = await members();
    expect(remaining.find(m => m.userId === memberId)).toMatchObject({ email, role: "member" });
    expect(remaining.some(m => m.userId === unclaimed)).toBe(false);
    const token = pending.split("#/activate/")[1];
    expect(token).toBeTruthy();
    expect((await post(temporary, "activate/lookup", { token })).status()).toBe(404);
    expect((await post(temporary, "sign-in/password", { email, password: MEMBER_PASSWORD })).ok()).toBe(true);
    expect((await session(temporary)).user.id).toBe(memberId);
  } finally {
    await temporary.close();
    await permanent.close();
    await server.stop();
  }
});

test("BP70: an administrator can hide and recover the sample member prompt", async ({ page }) => {
  test.setTimeout(160_000);
  const origin = "https://first-run.test";
  const server = await freshServer(`${SAMPLE_TEAM_MODULES},workbench`, "embedded", { WORKSPACE_URL: origin });
  try {
    await page.route("https://first-run.test/**", async route => {
      const url = new URL(route.request().url());
      const response = await route.fetch({ url: server.origin + url.pathname + url.search });
      await route.fulfill({ response });
    });
    await page.goto(server.link);
    await makeAdministrator(page);
    await page.getByRole("combobox", { name: "Industry example" }).selectOption("small-team");
    await page.getByRole("button", { name: "Open sample workspace" }).click();
    const modal = page.getByRole("dialog", { name: "Share demo accounts" });
    await expect(modal).toContainText("5 sample teammates", { timeout: 90_000 });
    await expect(modal).not.toContainText("This address opens on this device only.");
    await modal.getByRole("button", { name: "Close" }).click();
    await expect(modal).toHaveCount(0);
    await page.goto(origin + "/#/workbench");
    await page.reload();
    const entry = page.getByRole("button", { name: "Share demo", exact: true });
    await expect(entry).toBeVisible();
    await expect(modal).toHaveCount(0);
    await entry.click();
    await modal.getByRole("checkbox", { name: "Don’t show again" }).check();
    await page.keyboard.press("Escape");
    await expect(entry).toHaveCount(0);
    await expect.poll(async () => page.evaluate(async () => {
      const result = await fetch("/workspace-api/capabilities/organization.starterpack.list", {
        method: "POST", headers: { "Content-Type": "application/json" }, body: "{}",
      });
      const { packs } = await result.json();
      return packs.find((pack: { id: string }) => pack.id === "small-team")?.sharing?.prompt;
    })).toBe("hidden");
    await page.reload();
    await expect(page.locator(".og-share-trigger")).toHaveCount(0);
    await page.goto(origin + "/#/admin/p/organization.starterPacks");
    await entry.click();
    await expect(modal.getByRole("listitem")).toHaveCount(5);
  } finally {
    await server.stop();
  }
});
