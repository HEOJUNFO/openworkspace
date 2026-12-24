import { test, expect, type Page } from "@playwright/test";
import type { AppliedStarterPack } from "../platform/core/src/starter-packs";
import { CORE, freshServer, makeAdministrator } from "./support/first-run";
import { expectContrast } from "./support/contrast";
import { openPhonePeer } from "./support/phone-peer";
import { api, call, closeAccounts, prepareAccounts, sessionUserId, setAccountLanguage, visit } from "./support/accounts";

test.skip(process.env.WORKSPACE_TESTING !== "1" || !process.env.WORKSPACE_PHONE_BINARY, "Requires an isolated phone test installation");
test.use({ launchOptions: { args: ["--use-fake-device-for-media-stream", "--use-fake-ui-for-media-stream", "--autoplay-policy=no-user-gesture-required"] } });

async function measureAudio(page: Page) {
  await page.addInitScript(() => {
    const original = RTCPeerConnection.prototype.setRemoteDescription;
    RTCPeerConnection.prototype.setRemoteDescription = function (...args: Parameters<typeof original>) {
      Object.assign(window, { phonePeer: this });
      return original.apply(this, args);
    };
  });
}

async function heard(page: Page) {
  return page.evaluate(async () => {
    const peer = (window as Window & { phonePeer?: RTCPeerConnection }).phonePeer;
    if (!peer) return false;
    const report = await peer.getStats();
    return Array.from(report.values()).some(stat => stat.type === "inbound-rtp" && stat.packetsReceived > 10 && stat.totalAudioEnergy > 0);
  });
}

const screenshots = process.env.OWS_PHONE_SCREENSHOTS;
async function capture(page: Page, name: string) {
  if (!screenshots) return;
  await page.mouse.move(4, 4);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: `${screenshots}/${name}.png`, animations: "disabled" });
}

interface Settings {
  revision: number;
  ready: boolean;
  enabled: boolean;
  retention: number;
  extensions: { user: string; number: string }[];
  lines: { id: string; recipient: string; callers: string[]; prefixes: string[] }[];
}

test("PHAT-02 to PHAT-05, PHAT-09, PHAT-12 · extensions, browser audio and the Calls dock", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Ada Lovelace");
  const [owner, person] = pages;
  try {
    const settings = () => call<Settings>(owner, "rtc.phone.settings");
    const initial = await settings();
    expect(initial.ready).toBe(true);
    expect(initial.lines).toHaveLength(0);
    const adminId = await sessionUserId(owner), user = await sessionUserId(person);
    const reset = { enabled: false, extensions: [], lines: [], revision: initial.revision, retention: 90 };
    if (initial.enabled) await call(owner, "rtc.phone.configure", reset);
    const forbidden = await person.request.post(api("capabilities/rtc.phone.settings"), { data: {} });
    expect(forbidden.ok()).toBe(false);
    await setAccountLanguage(owner, "zh-CN");
    await setAccountLanguage(person, "zh-CN");
    await call(owner, "organization.starterpack.apply", { packId: "sales-support", components: ["departments"], locale: "zh-CN" });
    await visit(owner, "#/admin/p/organization.starterPacks");
    await expect(owner.getByRole("link", { name: "分配电话分机" })).toHaveCount(0);
    await visit(owner, "#/admin/p/rtc.settings");
    const panel = owner.locator(".bp-phone");
    await panel.getByRole("switch").click();
    await expect(panel.getByRole("button", { name: "按行业模板分配" })).toHaveCount(0);
    await panel.getByLabel("Hedy Lamarr", { exact: true }).check();
    await panel.getByLabel("Ada Lovelace", { exact: true }).check();
    expect((await settings()).extensions).toHaveLength(0);
    await panel.getByRole("button", { name: "保存更改" }).click();
    await expect(panel.getByRole("status")).toBeVisible();
    const cfg = await settings();
    expect(cfg.extensions).toMatchObject([
      { user: adminId, number: "1001" },
      { user, number: "1002" },
    ]);
    expect(cfg.lines).toHaveLength(0);
    await owner.reload();
    await expect(panel.getByLabel("Hedy Lamarr 的分机")).toHaveValue("1001");
    await expect(panel.getByLabel("Ada Lovelace 的分机")).toHaveValue("1002");
    const collision = await owner.request.post(api("capabilities/rtc.phone.configure"), {
      data: { ...reset, revision: cfg.revision, enabled: true, extensions: cfg.extensions.map(e => ({ ...e, number: "1002" })) },
    });
    expect(collision.ok()).toBe(false);
    await capture(owner, "admin");
    if (await panel.getByRole("button", { name: "Twilio" }).isVisible()) {
      for (const provider of ["Twilio", "Telnyx", "通用 SIP 或企业总机"]) {
        await panel.getByRole("button", { name: provider }).click();
        await expect(panel.locator(".bp-wizard")).toBeVisible();
        await capture(owner, provider === "Twilio" ? "twilio" : provider === "Telnyx" ? "telnyx" : "sip");
        if (provider === "Telnyx") {
          await panel.locator(".bp-wizard summary").click();
          await panel.getByLabel("SIP 信令协议").selectOption("tls");
          await expect(panel.getByLabel(/要求加密音频/)).toBeChecked();
          await expect(panel.getByLabel("音频编码")).toHaveValue("auto");
          await panel.getByLabel("未带国家代码的号码").selectOption("CN");
          await capture(owner, "telnyx-advanced");
        }
        await panel.getByRole("button", { name: "取消" }).click();
      }
    }
    for (const page of pages) await measureAudio(page);
    await visit(person, "#/meet/calls");
    await visit(owner, "#/meet/calls");
    await expect(person.locator(".mp-info")).toContainText("1002");
    await owner.locator(".mp-toggle").click();
    for (const digit of "1002") await owner.locator(".mp-keys").getByRole("button", { name: digit, exact: true }).click();
    const dial = owner.getByRole("button", { name: "拨打 1002" });
    await expect(dial).toBeEnabled();
    await expect(person.getByRole("alertdialog", { name: "电话来电" })).toHaveCount(0);
    await capture(owner, "dial");
    await owner.setViewportSize({ width: 390, height: 844 });
    await capture(owner, "mobile");
    await owner.setViewportSize({ width: 1440, height: 940 });
    await dial.click();
    const incoming = person.getByRole("alertdialog", { name: "电话来电" });
    await expect(incoming).toContainText("1001");
    await expect(incoming).toContainText("Hedy Lamarr");
    await capture(person, "incoming");
    await person.setViewportSize({ width: 390, height: 844 });
    await capture(person, "mobile-incoming");
    await capture(owner, "ringing");
    await incoming.getByRole("button", { name: "接听" }).click();
    for (const page of pages) await expect(page.locator(".mp-active strong")).toHaveText(/^\d+:\d\d$/);
    for (const page of pages) await expect.poll(() => heard(page)).toBe(true);
    await capture(owner, "connected");
    await expect(person.locator(".mp-tools button")).toHaveCount(6);
    await expect(person.locator(".mp-tools .mc-mini-leave")).toBeInViewport({ ratio: 1 });
    await expectContrast(person.locator(".mp-tools .mc-mini-leave span"), 3);
    const controls = owner.locator(".mp-tools");
    await controls.getByRole("button", { name: "通话详情" }).click();
    const details = owner.getByRole("dialog", { name: "通话详情" });
    await expect(details).toContainText("1001");
    await expect(details).toContainText("1002");
    await capture(owner, "details");
    await owner.keyboard.press("Escape");
    await controls.getByRole("button", { name: "静音" }).click();
    await expect(controls.locator(".mc-mini-icon")).toHaveAttribute("aria-pressed", "true");
    await controls.getByRole("button", { name: "音频设备" }).click();
    const audio = owner.getByRole("dialog", { name: "音频设备" });
    const mic = audio.getByLabel("麦克风");
    await expect(mic).toBeEnabled();
    const speaker = audio.getByLabel("扬声器");
    await expect(speaker).toBeVisible();
    await capture(owner, "audio");
    if (await speaker.isEnabled()) {
      await speaker.selectOption({ index: 1 });
      await expect(speaker).toBeEnabled();
      await expect(speaker).not.toHaveValue("");
    }
    await mic.selectOption({ index: 1 });
    await expect(mic).toBeEnabled();
    await expect(mic).not.toHaveValue("");
    await expect.poll(() => owner.evaluate(() => (window as Window & { phonePeer?: RTCPeerConnection }).phonePeer?.getSenders()[0].track?.enabled)).toBe(false);
    await audio.getByRole("button", { name: "关闭" }).click();
    await capture(person, "mobile-connected");
    await person.setViewportSize({ width: 1440, height: 940 });
    await owner.setViewportSize({ width: 390, height: 844 });
    await controls.getByRole("button", { name: "收起" }).click();
    await expect(owner.getByRole("heading", { name: "最近的通话" })).toBeVisible();
    await expect(owner.locator(".mc-mini")).toBeVisible();
    await expect(owner.locator(".mh-rail a.current")).toBeInViewport({ ratio: 1 });
    const dock = await owner.locator(".mc-mini").boundingBox();
    const rail = await owner.locator(".mh-rail").boundingBox();
    expect(dock!.y + dock!.height).toBeLessThanOrEqual(rail!.y);
    await capture(owner, "mobile-dock");
    await owner.getByRole("link", { name: "返回通话" }).click();
    await owner.setViewportSize({ width: 1440, height: 940 });
    await expect(controls.getByRole("button", { name: "取消静音" })).toBeVisible();
    await expect.poll(() => heard(owner)).toBe(true);
    await capture(owner, "muted");
    await owner.evaluate(() => { location.hash = "#/files"; });
    // The dock can render while the previous application is still mounted.
    await expect(owner.locator(".mh-calls")).toHaveCount(0);
    await expect(owner.locator(".mc-mini")).toBeVisible();
    await capture(owner, "dock");
    await owner.getByRole("link", { name: "返回通话" }).click();
    await owner.locator(".mp-active .mc-mini-leave").click();
    await expect(person.locator(".mp-active")).toHaveCount(0);
    for (const page of pages) await expect(page.locator(".mh-history")).toContainText("已接通");
    await capture(person, "history");
    await owner.locator(".mh-history li").filter({ hasText: "1002" }).first().getByRole("button", { name: "查看号码" }).click();
    await expect(dial).toBeEnabled();
    await dial.click();
    await incoming.getByRole("button", { name: "拒绝" }).click();
    await expect(owner.locator(".mp-active")).toHaveCount(0);
    await expect(owner.locator(".mh-history")).toContainText("已拒绝");
    await expect(dial).toBeEnabled();
    await dial.click();
    await expect(incoming).toBeVisible();
    await owner.locator(".mp-active .mc-mini-leave").click();
    await expect(incoming).toHaveCount(0);
    await expect(person.locator(".mh-history")).toContainText("未接来电");
  } finally { await closeAccounts(pages); }
});

test("PHONE-010 · one employee list preserves personal extensions across languages and bulk assignment", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Ada Lovelace");
  const [owner, member] = pages;
  try {
    const id = await sessionUserId(member);
    const settings = () => call<Settings>(owner, "rtc.phone.settings");
    const { revision } = await settings();
    await call(owner, "rtc.phone.configure", {
      enabled: true, revision, retention: 90, extensions: [{ user: id, number: "4321" }], lines: [],
    });
    await setAccountLanguage(owner, "en-US");
    const panel = owner.locator(".bp-phone");
    const assign = panel.getByRole("button", { name: /Assign missing extensions/ });
    for (const pack of ["google", "slack"]) {
      await visit(owner, `?pack=${pack}#/admin/p/rtc.settings`);
      const guide = panel.getByRole("button", { name: "Internal call setup" });
      const access = panel.getByRole("button", { name: "External lines for Ada Lovelace" });
      for (const [width, height] of [[1440, 940], [390, 844]]) {
        await owner.setViewportSize({ width, height });
        for (const theme of ["light", "dark"]) {
          await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
          await access.hover();
          await expectContrast(access.locator(".bp-direct"));
          await expectContrast(access.locator(".bp-permission"));
          expect(await panel.locator(".bp-roster").evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
        }
      }
      await access.click();
      await owner.getByRole("dialog").getByRole("button", { name: "Telnyx" }).click();
      await expect(panel.locator(".bp-wizard")).toBeVisible();
      await panel.getByRole("button", { name: "Cancel" }).click();
      await guide.click();
      for (const [width, height] of [[1440, 940], [390, 844]]) {
        await owner.setViewportSize({ width, height });
        for (const theme of ["light", "dark"]) {
          await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
          const next = panel.getByRole("button", { name: "Next", exact: true });
          await next.hover();
          await expectContrast(next);
          await next.click();
          const field = panel.getByLabel("Extension for Ada Lovelace");
          await expect(field).toHaveValue("4321");
          expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
          await panel.getByRole("button", { name: "Back", exact: true }).click();
        }
      }
      await panel.getByRole("button", { name: "Cancel" }).click();
      await expect(panel.getByRole("button", { name: "Assign by industry" })).toHaveCount(0);
      await panel.getByRole("searchbox").fill("Hedy");
      await expect(assign).toContainText("(1)");
      for (const [width, height] of [[1440, 940], [390, 844]]) {
        await owner.setViewportSize({ width, height });
        for (const theme of ["light", "dark"]) {
          await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
          await assign.hover();
          await expectContrast(assign);
          const list = panel.locator(".bp-roster");
          expect(await list.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
          if (screenshots) {
            await list.scrollIntoViewIfNeeded();
            await list.screenshot({ path: `${screenshots}/roster-${pack}-${width}-${theme}.png`, animations: "disabled" });
          }
        }
      }
    }
    await assign.click();
    await panel.getByRole("searchbox").clear();
    await expect(panel.getByLabel("Extension for Hedy Lamarr")).toHaveValue("1001");
    await expect(panel.getByLabel("Extension for Ada Lovelace")).toHaveValue("4321");
    await panel.getByRole("button", { name: "Save changes" }).click();
    await expect(panel.getByText("Changes saved")).toBeVisible();
    await setAccountLanguage(owner, "zh-CN");
    await visit(owner, "#/admin/p/rtc.settings");
    await expect(panel.getByLabel("Ada Lovelace 的分机")).toHaveValue("4321");
    await panel.getByRole("checkbox", { name: "Hedy Lamarr" }).uncheck();
    await panel.getByRole("button", { name: "保存更改" }).click();
    await expect(panel.getByText("更改已保存")).toBeVisible();
    expect((await settings()).extensions).toEqual([{ user: id, number: "4321" }]);
    await panel.getByRole("button", { name: "内线设置向导" }).click();
    await panel.getByRole("checkbox", { name: "Hedy Lamarr" }).check();
    await panel.getByRole("button", { name: "下一步" }).click();
    await panel.getByLabel("Hedy Lamarr 的分机").fill("4321");
    await expect(panel.getByRole("button", { name: "保存更改" })).toBeDisabled();
    await expect(panel.getByRole("alert").first()).toContainText("分机号重复");
    await owner.keyboard.press("Escape");
    await expect(panel.getByRole("switch")).toBeChecked();
    expect((await settings()).extensions).toEqual([{ user: id, number: "4321" }]);
  } finally { await closeAccounts(pages); }
});

test("PHAT-08 to PHAT-10 · SIP registration, call challenge, two-way media, keypad, incoming routing and remote hang-up", async ({ browser }) => {
  test.skip(process.env.WORKSPACE_PHONE_SIP_BIND !== "127.0.0.1:16576" || process.env.WORKSPACE_PHONE_HOSTS !== "127.0.0.1:16577", "Local SIP fixture only");
  const peer = await openPhonePeer(16577, 16576);
  const pages = await prepareAccounts(browser, "Ada Lovelace");
  const [owner, member] = pages;
  const get = () => call<Settings>(owner, "rtc.phone.settings");
  const original = await get();
  const adminId = await sessionUserId(owner), user = await sessionUserId(member);
  const extensions = [{ user: adminId, number: "1001" }, { user, number: "1002" }];
  const profile = { enabled: true, extensions, retention: 90 };
  try {
    expect(original.lines).toHaveLength(0);
    await call(owner, "rtc.phone.configure", { ...profile, lines: [], revision: original.revision });
    await setAccountLanguage(owner, "zh-CN");
    await setAccountLanguage(member, "zh-CN");
    await measureAudio(owner);
    await measureAudio(member);
    await visit(owner, "#/admin/p/rtc.settings");
    const panel = owner.locator(".bp-phone");
    const access = panel.getByRole("button", { name: "Ada Lovelace 的外线" });
    const dialog = owner.getByRole("dialog", { name: "Ada Lovelace 的外线" });
    await access.click();
    await dialog.getByRole("button", { name: "通用 SIP 或企业总机" }).click();
    await panel.getByLabel("线路名称").fill("办公室");
    await panel.getByLabel("公司号码").fill("+12025550142");
    await panel.getByLabel("SIP 服务器").fill("127.0.0.1:16577");
    await panel.getByLabel("SIP 用户名").fill("office");
    await panel.getByLabel("SIP 密码").fill(crypto.randomUUID());
    await panel.getByText("下一步").click();
    await expect(panel.getByLabel("来电响铃成员")).toHaveValue(user);
    await expect(panel.getByLabel("允许外呼")).not.toBeChecked();
    await panel.getByLabel("允许外呼").check();
    await panel.locator("fieldset").getByLabel("Hedy Lamarr").check();
    await panel.getByLabel(/允许拨打的号码前缀/).fill("+1202");
    await panel.getByText("检查配置").click();
    await expect(panel.getByText("保存线路")).toBeVisible();
    expect(peer.evidence.invites).toBe(0);
    expect(peer.evidence.registered).toBe(0);
    await capture(owner, "review");
    await panel.getByText("保存线路").click();
    await expect.poll(() => peer.evidence.registered).toBeGreaterThan(0);
    await expect(access).toContainText("+12025550142");
    await expect(access).toContainText("已关闭");
    await expect(panel.getByRole("button", { name: "Hedy Lamarr 的外线" })).toContainText("已开启");
    await expect(panel.getByRole("checkbox", { name: "Ada Lovelace" })).toBeDisabled();
    await capture(owner, "member-lines");
    for (const allow of [true, false]) {
      await access.click();
      await expect(dialog.getByLabel("专属外线")).toBeChecked();
      await dialog.getByLabel("允许外呼").setChecked(allow);
      if (allow) await capture(owner, "member-permission");
      await dialog.getByRole("button", { name: "下一步" }).click();
      await expect(panel.getByLabel("来电响铃成员")).toHaveValue(user);
      await panel.getByText("检查配置").click();
      await panel.getByText("保存线路").click();
      await expect(access).toContainText(allow ? "已开启" : "已关闭");
      expect((await get()).lines[0]).toMatchObject({ recipient: user, callers: allow ? [adminId, user] : [adminId], prefixes: ["+1202"] });
    }
    for (const direct of [false, true]) {
      await access.click();
      await dialog.getByLabel("专属外线").setChecked(direct);
      await dialog.getByRole("button", { name: "下一步" }).click();
      await panel.getByText("检查配置").click();
      await panel.getByText("保存线路").click();
      await expect(access).toContainText(direct ? "+12025550142" : "设置外线");
      expect((await get()).lines[0]).toMatchObject({ recipient: direct ? user : "", callers: [adminId] });
    }
    const current = await get();
    expect(JSON.stringify(current)).not.toContain('"secret"');
    expect(JSON.stringify(current)).not.toContain('"password"');
    const device = crypto.randomUUID();
    for (const [page, number] of [[owner, "911"], [owner, "+44205550142"], [member, "+12025550144"]] as const) {
      const reply = await page.request.post(api("capabilities/rtc.phone.prepare"), { data: { number, device } });
      expect(reply.ok()).toBe(false);
    }
    await visit(member, "#/meet/calls");
    await panel.getByText("测试与诊断").click();
    await panel.getByRole("button", { name: "检查信令" }).click();
    await expect(panel.locator(".bp-diagnostics strong")).toContainText("SIP 200");
    expect(peer.evidence.probes).toBe(1);
    await panel.getByLabel("测试被叫号码").fill("2025550144");
    await capture(owner, "diagnostics");
    await panel.getByRole("button", { name: "在 Meet 预览" }).click();
    await expect(owner.locator(".mh-calls-input input")).toHaveValue("+12025550144");
    const button = owner.getByRole("button", { name: "拨打 +12025550144" });
    await expect(button).toBeEnabled();
    await capture(owner, "outgoing");
    await owner.locator(".mp-toggle").click();
    await expect(owner.locator(".mp-route")).toContainText("办公室");
    await expect(button).toBeEnabled();
    await capture(owner, "external-dial");
    expect(peer.evidence.invites).toBe(0);
    await button.click();
    await expect.poll(() => peer.evidence.accepted).toBe(1);
    await expect.poll(() => peer.evidence.audio).toBeGreaterThan(10);
    await expect.poll(() => heard(owner)).toBe(true);
    await owner.getByRole("button", { name: "保持", exact: true }).click();
    await expect(owner.locator(".mp-party strong")).toHaveText("通话保持中");
    await capture(owner, "held");
    const count = peer.evidence.audio;
    const heldAt = Date.now();
    await expect.poll(() => Date.now() - heldAt).toBeGreaterThan(450);
    expect(peer.evidence.audio).toBe(count);
    await owner.getByRole("button", { name: "恢复通话" }).click();
    await expect.poll(() => peer.evidence.audio).toBeGreaterThan(count + 5);
    await owner.getByRole("button", { name: "拨号键盘" }).click();
    await owner.locator(".mp-keys").getByRole("button", { name: "5" }).click();
    await expect.poll(() => peer.evidence.digit).toBe(5);
    await capture(owner, "sip-call");
    await owner.setViewportSize({ width: 390, height: 844 });
    await capture(owner, "mobile-tones");
    await owner.setViewportSize({ width: 320, height: 640 });
    await expect(owner.locator(".mp-active .mc-mini-leave")).toBeInViewport({ ratio: 1 });
    await owner.locator(".mp-keys").getByRole("button", { name: "0", exact: true }).click({ delay: 620 });
    await expect.poll(() => peer.evidence.digit).toBe(0);
    await owner.keyboard.press("7");
    await expect.poll(() => peer.evidence.digit).toBe(7);
    await owner.keyboard.press("Escape");
    await expect(owner.getByRole("button", { name: "拨号键盘" })).toBeFocused();
    await expect(owner.locator(".mp-active .mc-mini-leave")).toBeInViewport({ ratio: 1 });
    await owner.setViewportSize({ width: 390, height: 844 });
    await capture(owner, "mobile-external");
    await owner.locator(".mp-active .mc-mini-leave").click();
    await expect.poll(() => peer.evidence.released).toBe(1);
    await owner.setViewportSize({ width: 1440, height: 940 });
    peer.ring("+12025550199");
    await expect.poll(() => peer.evidence.unknown).toBeGreaterThan(0);
    peer.ring("+12025550142");
    const alert = member.getByRole("alertdialog", { name: "电话来电" });
    await expect(alert).toContainText("+12025550144");
    await capture(member, "external-incoming");
    await alert.getByRole("button", { name: "接听" }).click();
    await expect.poll(() => peer.evidence.answered).toBeGreaterThan(0);
    await expect.poll(() => heard(member)).toBe(true);
    await member.getByRole("button", { name: "转接" }).click();
    const transfer = member.getByRole("dialog", { name: "转接" });
    await transfer.locator("select").selectOption(adminId);
    await capture(member, "transfer");
    await transfer.getByRole("button", { name: "转接" }).click();
    await expect(member.locator(".mp-active")).toHaveCount(0);
    await owner.getByRole("alertdialog").getByRole("button", { name: "接听" }).click();
    await expect.poll(() => heard(owner)).toBe(true);
    expect(peer.evidence.answered).toBe(1);
    peer.hangUp();
    await expect(owner.locator(".mp-active")).toHaveCount(0);
    await expect(member.locator(".mp-active")).toHaveCount(0);
    expect(peer.evidence.accepted).toBe(1);
    expect(peer.evidence.challenges).toBeGreaterThanOrEqual(2);
    await visit(owner, "#/admin/p/rtc.settings");
    await expect(panel.locator(".bp-line")).toContainText("2 次通话");
    await expect(panel.locator(".bp-registration")).toHaveText("已注册");
    await capture(owner, "status");
    await panel.getByRole("button", { name: "暂停", exact: true }).click();
    await expect(panel.locator(".bp-line")).toContainText("已暂停");
    await expect(access).toContainText("已暂停");
    const denied = await owner.request.post(api("capabilities/rtc.phone.prepare"), { data: { number: "+12025550144", device } });
    expect(denied.ok()).toBe(false);
    const beforeResume = peer.evidence.registered;
    await panel.getByRole("button", { name: "恢复", exact: true }).click();
    await expect.poll(() => peer.evidence.registered).toBeGreaterThan(beforeResume);
    const registrations = peer.evidence.registered;
    await panel.getByRole("button", { name: "添加号码" }).click();
    await expect(panel.getByLabel("SIP 密码")).toHaveCount(0);
    await panel.getByLabel("线路名称").fill("客户支持");
    await panel.getByLabel("公司号码").fill("2025550155");
    await panel.getByText("下一步").click();
    await panel.getByLabel("来电响铃成员").selectOption(user);
    await panel.locator(".bp-group summary").click();
    await panel.locator(".bp-group").getByLabel(/Hedy Lamarr/).check();
    await capture(owner, "group");
    await owner.setViewportSize({ width: 390, height: 844 });
    await expect.poll(() => panel.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
    await capture(owner, "mobile-group");
    await owner.setViewportSize({ width: 1440, height: 940 });
    await panel.getByText("检查配置").click();
    await panel.getByText("保存线路").click();
    await expect(panel.locator(".bp-connection")).toHaveCount(1);
    await expect(access).toContainText("同时响铃");
    await access.click();
    await dialog.getByLabel("公司号码").selectOption({ index: 1 });
    await expect(dialog.getByLabel("专属外线")).toHaveCount(0);
    await expect(dialog).toContainText("Hedy Lamarr");
    await owner.keyboard.press("Escape");
    await expect(panel.locator(".bp-line")).toHaveCount(2);
    await expect(panel.locator(".bp-line").last()).toContainText("+12025550155");
    await capture(owner, "numbers");
    await visit(owner, "#/meet/calls");
    peer.ring("2025550155");
    const ownerAlert = owner.getByRole("alertdialog", { name: "电话来电" });
    await expect(ownerAlert).toContainText("客户支持");
    await expect(alert).toContainText("客户支持");
    await ownerAlert.getByRole("button", { name: "接听" }).click();
    await expect(alert).toHaveCount(0);
    await expect.poll(() => peer.evidence.answered).toBe(2);
    expect(peer.evidence.registered).toBe(registrations);
    peer.hangUp();
    await expect(owner.locator(".mp-active")).toHaveCount(0);
    await owner.locator(".mh-calls-input input").fill("12025550144");
    peer.reject();
    await owner.getByRole("button", { name: "拨打 +12025550144" }).click();
    await expect(owner.locator(".mh-history")).toContainText("SIP 403");
    await expect(owner.locator(".mh-problem")).toContainText("SIP 403");
    await capture(owner, "failed-call");
    await visit(owner, "#/admin/p/rtc.settings");
    await panel.locator(".bp-diagnostics summary").first().click();
    await expect(panel.locator(".bp-failure")).toContainText("拒绝");
    await capture(owner, "rejected");
  } finally {
    console.info("Local SIP fixture", peer.evidence);
    if (original.lines.length === 0) await call(owner, "rtc.phone.configure", { ...profile, revision: (await get()).revision, lines: [], terminate: true });
    peer.close();
    await closeAccounts(pages);
  }
});

test("PHAT-01, PHAT-03 and PHAT-04 · Contacts, blocked microphone, meeting busy, reload and disabling only Phone", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Ada Lovelace");
  const [owner, member] = pages;
  const get = () => call<Settings>(owner, "rtc.phone.settings");
  const initial = await get();
  try {
    expect(initial.lines).toHaveLength(0);
    const user = await sessionUserId(member), adminId = await sessionUserId(owner);
    const extensions = [{ user: adminId, number: "1001" }, { user, number: "1002" }];
    const profile = { enabled: true, extensions, lines: [], retention: 90 };
    await call(owner, "rtc.phone.configure", { ...profile, revision: initial.revision });
    for (const page of pages) await setAccountLanguage(page, "en-US");
    const name = `Office phone ${crypto.randomUUID().slice(0, 6)}`;
    await call(owner, "contacts.contact.create", { contact: { name: { full: name }, phones: [{ value: "1002", kind: "work" }] } });
    await visit(owner, "#/contacts");
    await owner.locator(".ct-book-row").filter({ hasText: name }).getByText(name, { exact: true }).click();
    await expect(owner.locator('a[href="tel:1002"]')).toBeVisible();
    await owner.getByRole("button", { name: "Call in Meet" }).click();
    const dial = owner.getByRole("button", { name: "Call 1002" });
    await expect(dial).toBeEnabled();
    const status = () => call<{ call?: { id: string } }>(member, "rtc.phone.status");
    expect((await status()).call).toBeUndefined();
    await owner.evaluate(() => {
      navigator.mediaDevices.getUserMedia = async () => { throw Object.assign(Error("Permission denied"), { name: "NotAllowedError" }); };
    });
    await dial.click();
    await expect(owner.getByRole("alert").filter({ hasText: "Allow microphone access" })).toBeVisible();
    expect((await status()).call).toBeUndefined();
    await visit(owner, "?pack=slack#/meet/calls");
    const input = owner.locator(".mh-calls-input input");
    await input.fill("1002");
    await expect(dial).toBeEnabled();
    await capture(owner, "english");
    const { meeting } = await call<{ meeting: { code: string } }>(member, "meet.meeting.create", {});
    await visit(member, "#/meet/" + meeting.code);
    await member.getByRole("button", { name: "Join now" }).click();
    await expect(member.getByTestId("tile").first()).toBeVisible();
    await dial.click();
    await expect(owner.locator(".mh-problem").first()).toBeVisible();
    expect((await status()).call).toBeUndefined();
    await expect(member.locator(".meet-incoming")).toHaveCount(0);
    await member.getByRole("button", { name: "Leave call" }).click();
    await expect(member.getByRole("heading", { name: "You left the meeting" })).toBeVisible();
    await input.fill("");
    await input.fill("1002");
    await expect(dial).toBeEnabled();
    await dial.click();
    const alert = member.getByRole("alertdialog", { name: "Incoming phone call" });
    await expect(alert).toBeVisible();
    await capture(member, "ring-overlay");
    await owner.reload();
    await expect(alert).toHaveCount(0, { timeout: 40000 });
    expect((await status()).call).toBeUndefined();
    await call(owner, "rtc.phone.configure", { ...profile, revision: (await get()).revision, enabled: false });
    await visit(owner, "#/meet/calls");
    await expect(owner.locator(".mh-calls-input input")).toBeVisible();
    await expect(owner.locator(".mp-toggle")).toHaveCount(0);
    await expect(owner.locator(".mh-people")).toContainText("Ada Lovelace");
    await capture(owner, "disabled");
  } finally { await closeAccounts(pages); }
});

test("PHAT-02 · Calls keeps recipients visible across searches and aligns names with and without extensions", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Ada Lovelace", "Grace Hopper", "Katherine Johnson");
  const [owner, ada] = pages;
  const settings = () => call<Settings>(owner, "rtc.phone.settings");
  const initial = await settings();
  try {
    expect(initial.lines).toHaveLength(0);
    const extensions = [{ user: await sessionUserId(owner), number: "1001" }, { user: await sessionUserId(ada), number: "1002" }];
    await call(owner, "rtc.phone.configure", { enabled: true, extensions, lines: [], retention: 90, revision: initial.revision });
    for (const pack of ["google", "slack"]) {
      const chinese = pack === "slack";
      await setAccountLanguage(owner, chinese ? "zh-CN" : "en-US");
      await visit(owner, `?pack=${pack}#/meet/calls`);
      const search = owner.locator(".mh-calls-input input");
      const recipients = owner.locator(".mh-recipients");
      const clear = owner.getByRole("button", { name: chinese ? "清空选择" : "Clear selection" });
      const directory = owner.locator(".mh-people");
      const extension = directory.getByRole("button", { name: chinese ? "分机 1002" : "Extension 1002" });
      const row = (name: string) => directory.locator(":scope > li").filter({ hasText: name });
      await expect(extension).toBeEnabled();
      await expect(directory).not.toContainText("Hedy Lamarr");
      for (const name of ["Grace Hopper", "Ada Lovelace", "Katherine Johnson"]) await row(name).getByRole("checkbox").check();
      await expect(recipients.locator(":scope > li")).toHaveCount(3);
      await expect(owner.getByRole("button", { name: chinese ? "呼叫 3 人" : "Call 3 people" })).toBeVisible();
      await expect(extension).toBeDisabled();
      for (const width of [1440, 390, 320]) {
        await owner.setViewportSize({ width, height: 844 });
        await expect(clear).toBeInViewport({ ratio: 1 });
        const field = (await owner.locator(".mh-calls-input").boundingBox())!;
        expect((await clear.boundingBox())!.y - field.y - field.height).toBeGreaterThanOrEqual(10);
        const start = async (name: string) => (await row(name).locator("strong").boundingBox())!.x;
        expect(await start("Ada Lovelace")).toBeCloseTo(await start("Grace Hopper"), 0);
        const avatar = (await row("Ada Lovelace").locator(".pp-avatar").boundingBox())!;
        expect(await start("Ada Lovelace") - avatar.x - avatar.width).toBeLessThanOrEqual(14);
        expect(await owner.locator(".mh-calls").evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
        const person = row("Ada Lovelace").locator(".pc-face");
        await person.locator(".pp-avatar").hover();
        const card = person.getByRole("dialog");
        await expect(card).toContainText("1002");
        const box = (await card.boundingBox())!;
        const list = (await directory.boundingBox())!;
        const check = (await row("Grace Hopper").getByRole("checkbox").boundingBox())!;
        if (width === 1440) expect(box.x + box.width).toBeLessThan(list.x);
        else expect(box.x).toBeGreaterThan(check.x + check.width);
        expect(box.x + box.width).toBeLessThanOrEqual(width);
        await owner.keyboard.press("Escape");
        await expect(card).toHaveCount(0);
        await expect(directory.getByRole("checkbox", { checked: true })).toHaveCount(3);
        for (const theme of ["light", "dark"]) {
          await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
          await clear.hover();
          await expectContrast(clear);
          await row("Ada Lovelace").locator("strong").hover();
          await expectContrast(row("Ada Lovelace").locator("strong"));
          await expectContrast(row("Ada Lovelace").locator("small"));
          await expectContrast(extension);
          await capture(owner, `recipients-${pack}-${width}-${theme}`);
        }
      }
      await search.fill("Grace");
      await expect(directory).not.toContainText("Ada Lovelace");
      await recipients.getByRole("button", { name: chinese ? "移除 Ada Lovelace" : "Remove Ada Lovelace" }).press("Enter");
      await expect(search).toBeFocused();
      await expect(search).toHaveValue("Grace");
      await expect(recipients.locator(":scope > li")).toHaveCount(2);
      await search.fill("");
      await expect(row("Ada Lovelace").getByRole("checkbox")).not.toBeChecked();
      await clear.click();
      await expect(recipients).toHaveCount(0);
      await expect(directory.getByRole("checkbox", { checked: true })).toHaveCount(0);
      await expect(extension).toBeEnabled();
      await extension.click();
      await expect(owner.locator(".mp-readout input")).toHaveValue("1002");
    }
  } finally {
    if (!initial.lines.length) await call(owner, "rtc.phone.configure", {
      enabled: initial.enabled, extensions: initial.extensions, lines: [], retention: initial.retention, revision: (await settings()).revision,
    });
    await closeAccounts(pages);
  }
});

function teamServer() {
  const modules = `${CORE},files,drive,office,exchange,covers,features,approvals,automation,chat,calendar,projects,todos,notifications,rtc,meet,workbench`;
  return freshServer(modules, "embedded", {
    WORKSPACE_PHONE_SIP_BIND: "", WORKSPACE_PHONE_HOSTS: "", WORKSPACE_PHONE_SOURCES: "", WORKSPACE_PHONE_PUBLIC_IP: "",
  });
}

async function installTeam(page: Page, link: string) {
  await page.goto(link);
  await makeAdministrator(page);
  await page.getByRole("combobox", { name: "Industry example" }).selectOption("simulated-company");
  await page.getByRole("button", { name: "Open sample workspace" }).click();
  await page.waitForURL(/#\/chat\/c\//, { timeout: 90_000 });
  await expect(page.locator(".ch-file-links").first()).toBeVisible();
  // A starter message may cover the wizard's Next button on a short display.
  const notice = page.locator('[data-testid="attention-card"] .nt-at-card-close').first();
  await page.addLocatorHandler(notice, () => notice.click(), { noWaitAfter: true });
}

test("SET-015 and PHAT-03 · two employees sign in from Calls and Workbench and call each other without a carrier", async ({ page, browser }) => {
  const server = await teamServer();
  const first = await browser.newPage();
  const second = await browser.newPage();
  const { origin } = server;
  const dialog = page.getByRole("dialog", { name: "Share demo accounts" });
  const search = dialog.getByRole("searchbox");
  async function join(tab: Page, name: string, number: string) {
    await expect(dialog.getByRole("listitem")).toHaveCount(1);
    await expect(dialog.getByRole("listitem")).toContainText(number);
    await page.bringToFront();
    await dialog.getByRole("button", { name: "Copy login details for " + name }).click();
    await expect(dialog.getByRole("status")).toContainText("Login copied for " + name);
    const lines = (await page.evaluate(() => navigator.clipboard.readText())).split("\n");
    const address = lines[1].slice("Sign in at ".length);
    const password = lines[3].slice("Temporary password: ".length);
    const calls = origin + "/#/meet/calls";
    expect(lines.at(-1)).toBe(`Your extension is ${number}. After signing in, open Calls at ${calls}.`);
    expect(address.startsWith(origin + "/#/chat/c/") && !address.includes(password)).toBe(true);
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await tab.goto(address);
    const field = tab.locator('input[type="password"]');
    await field.fill(password);
    await field.press("Enter");
    await expect(tab.locator(".ch-file-links").first()).toBeVisible({ timeout: 35_000 });
    await tab.goto(calls);
    await expect(tab.locator(".mp-self")).toContainText(number);
  }
  try {
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin });
    for (const tab of [first, second]) await measureAudio(tab);
    await installTeam(page, server.link);
    await page.goto(origin + "/#/admin/p/rtc.settings");
    const panel = page.locator(".bp-phone");
    await panel.getByRole("button", { name: "Internal call setup" }).click();
    await expect(panel.getByRole("checkbox", { name: "Ada Lovelace" })).not.toBeChecked();
    await panel.getByRole("button", { name: "Next", exact: true }).click();
    await panel.getByRole("button", { name: "Save changes" }).click();
    const ari = panel.locator(".bp-member").filter({ hasText: "Ari Feld" });
    await ari.getByRole("link", { name: "Set up temporary sign-in" }).click();
    await expect(search).toHaveValue("Ari Feld");
    await expect(dialog).toContainText("8011");
    await capture(page, "from-calls");
    await join(first, "Ari Feld", "8011");
    await expect(ari).toContainText("Sign-in enabled");
    await page.goto(origin + "/#/workbench");
    const entry = page.getByRole("button", { name: "Share demo", exact: true });
    await expect(entry).toBeVisible();
    await expect(dialog).toBeHidden();
    await entry.click();
    await expect(dialog).toContainText("This address opens on this device only.");
    await search.fill("8014");
    await join(second, "Amina Khan", "8014");
    await page.goto(origin + "/#/admin/p/rtc.settings");
    await expect(panel.getByText("Sign-in enabled", { exact: true })).toHaveCount(2);
    for (const [caller, callee, from, to] of [[first, second, "8011", "8014"], [second, first, "8014", "8011"]] as const) {
      await caller.getByRole("button", { name: "Extension " + to }).click();
      await caller.getByRole("button", { name: "Call " + to }).click();
      const incoming = callee.getByRole("alertdialog", { name: "Incoming phone call" });
      await expect(incoming).toContainText(from);
      await incoming.getByRole("button", { name: "Answer" }).click();
      for (const tab of [caller, callee]) {
        await expect(tab.locator(".mp-active [role=timer]")).toBeVisible();
        await expect.poll(() => heard(tab)).toBe(true);
      }
      await callee.locator(".mp-active .mc-mini-leave").click();
      for (const tab of [caller, callee]) await expect(tab.locator(".mp-active")).toHaveCount(0);
    }
  } finally {
    await first.close();
    await second.close();
    await server.stop();
  }
});

test("SET-015 and PHAT-03 · an employee keeps the same extension through temporary calls, activation and cleanup", async ({ page, browser }) => {
  const server = await teamServer();
  const colleague = await browser.newPage();
  const origin = server.origin;
  const post = (tab: Page, path: string, data: object) => tab.request.post(origin + "/workspace-api/" + path, { headers: { origin }, data });
  const request = async (id: string, data: object = {}) => {
    const response = await post(page, "capabilities/" + id, data);
    expect(response.ok(), id).toBe(true);
    return response.json();
  };
  try {
    for (const tab of [page, colleague]) await measureAudio(tab);
    await installTeam(page, server.link);
    const { packs } = await request("organization.starterpack.list");
    const installed: AppliedStarterPack = packs.find((pack: { id: string }) => pack.id === "simulated-company").applied;
    const team = installed.resources.team!;
    const { principal } = await (await page.request.get(origin + "/workspace-api/session")).json();
    const { revision, extensions: initial } = await request("rtc.phone.settings");
    expect(initial).toHaveLength(20);
    await page.goto(origin + "/#/admin/p/rtc.settings");
    const panel = page.locator(".bp-phone");
    const setup = panel.getByRole("button", { name: "Internal call setup" });
    const next = panel.getByRole("button", { name: "Next", exact: true });
    const self = panel.getByRole("checkbox", { name: "Ada Lovelace" });
    await expect(setup).toBeEnabled();
    await capture(page, "guide-start");
    await setup.click();
    await expect(panel.getByRole("checkbox", { name: /Ari Feld/ })).toBeChecked();
    await self.check();
    await next.click();
    const number = panel.getByLabel("Extension for Ada Lovelace");
    await number.fill("9111");
    await expect(panel.getByRole("alert")).toContainText("reserved");
    await expect(panel.getByRole("button", { name: "Save changes" })).toBeDisabled();
    await panel.getByRole("button", { name: "Cancel" }).click();
    await expect(setup).toBeFocused();
    expect(await request("rtc.phone.settings")).toMatchObject({ revision, enabled: false, extensions: initial });
    await setup.click();
    await self.check();
    await capture(page, "guide-members");
    await next.click();
    await expect(number).toHaveValue("1001");
    await panel.getByRole("button", { name: "Back", exact: true }).click();
    await expect(self).toBeChecked();
    await next.click();
    await capture(page, "guide-numbers");
    await panel.getByRole("button", { name: "Save changes" }).click();
    await expect(panel.getByRole("heading", { name: "Extensions are set up" })).toBeVisible();
    expect(await request("rtc.phone.settings")).toMatchObject({
      enabled: true, extensions: [...initial, { user: principal.user.id, number: "1001" }], lines: [],
    });
    const employee = panel.locator(".bp-member").filter({ hasText: "Ari Feld" });
    await expect(employee).toContainText("8011");
    await capture(page, "guide-test");
    const status = await request("rtc.phone.status");
    expect(status.enabled).toBe(true);
    expect(status.extensions).toHaveLength(21);
    await panel.getByRole("button", { name: "Done", exact: true }).click();
    await expect(page.locator("#calls-checks")).toBeHidden();
    await page.getByText("Meeting settings and network diagnostics").click();
    await expect(page.locator("#calls-checks")).toBeVisible();
    await page.getByText("Meeting settings and network diagnostics").click();
    await capture(page, "guide-dashboard");
    const external = panel.getByRole("button", { name: "External lines for Ada Lovelace" });
    await expect(external).toContainText("Set up line");
    await expect(employee.locator("button")).toHaveCount(0);
    const signIn = employee.getByRole("link", { name: "Set up temporary sign-in" });
    await signIn.hover();
    await expectContrast(signIn);
    await expect(employee).toContainText("Internal only");
    const roster = panel.locator(".bp-roster");
    for (const [width, height] of [[390, 844], [1440, 940]]) {
      await page.setViewportSize({ width, height });
      await expect(employee.locator(".bp-permission")).toBeVisible();
      expect(await roster.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
      if (screenshots) await roster.screenshot({ path: `${screenshots}/employees-${width}.png`, animations: "disabled" });
    }
    const search = panel.getByRole("searchbox");
    await search.fill("8011");
    await expect(panel.locator(".bp-member")).toHaveCount(1);
    await employee.getByRole("textbox").fill("");
    await expect(signIn).toHaveCount(0);
    await expect(employee).toContainText("Sign-in needed");
    await employee.getByRole("textbox").pressSequentially("4321");
    await search.clear();
    await panel.getByRole("button", { name: "Save changes" }).click();
    await expect(panel.getByText("Changes saved")).toBeVisible();
    await expect(employee.getByRole("textbox")).toHaveValue("4321");
    await external.click();
    const dialog = page.getByRole("dialog", { name: "External lines for Ada Lovelace" });
    await expect(dialog).toContainText("WORKSPACE_PHONE_SIP_BIND");
    await dialog.getByLabel("Connect").selectOption("telnyx");
    const providerGuide = dialog.getByRole("link", { name: "Provider guide" });
    await expect(providerGuide).toHaveAttribute("href", /developers\.telnyx\.com/);
    for (const theme of ["dark", "light"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await providerGuide.hover();
      await expectContrast(providerGuide);
    }
    await expect(dialog.getByRole("textbox")).toHaveCount(0);
    await dialog.getByRole("button", { name: "Refresh line status" }).click();
    await expect(dialog.getByRole("button", { name: "Refresh line status" })).toBeEnabled();
    await capture(page, "member-setup");
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await panel.getByRole("button", { name: "Set up line", exact: true }).click();
    await expect(page.getByRole("dialog")).toContainText("WORKSPACE_PHONE_HOSTS");
    await page.keyboard.press("Escape");
    expect((await request("rtc.phone.settings")).lines).toEqual([]);
    await panel.getByRole("link", { name: "Open Calls" }).click();
    const people = page.locator(".mh-people");
    const row = people.locator(":scope > li").filter({ hasText: "Ari Feld" });
    const extension = row.getByRole("button", { name: "Extension 4321" });
    await expect(extension).toBeDisabled();
    for (const name of ["Amina Khan", "Ari Feld", "Daniel Scott"]) {
      await people.locator(":scope > li").filter({ hasText: name }).getByRole("checkbox").check();
    }
    const person = row.locator(".pc-face");
    await person.locator(".pp-avatar").hover();
    const card = person.getByRole("dialog");
    const dial = card.getByRole("button", { name: "Call extension 4321 from 1001" });
    await expect(card).toContainText("4321 · Inactive");
    await expect(dial).toBeDisabled();
    await expect(dial).toHaveAccessibleDescription(/enable sign-in/);
    if (screenshots) await page.screenshot({ path: `${screenshots}/template-pending.png`, animations: "disabled" });
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "Clear selection" }).click();
    await expect(extension).toBeDisabled();
    const access = { workspace: installed.workspace, packId: installed.packId, spaceId: team.spaceId, memberId: team.memberIds[10] };
    const result = await post(page, "account/sample-access", { ...access, action: "issue" });
    expect(result.ok()).toBe(true);
    const { issued } = await result.json();
    expect((await post(colleague, "account/sign-in/password", { email: issued.username, password: issued.password })).ok()).toBe(true);
    await colleague.goto(origin + "/#/meet/calls");
    await expect(colleague.getByRole("button", { name: "Extension 1001" })).toBeEnabled();
    await expect(extension).toBeEnabled();
    await person.locator(".pp-avatar").hover();
    await expect(dial).toBeEnabled();
    if (screenshots) await page.screenshot({ path: `${screenshots}/template-active.png`, animations: "disabled" });
    await dial.click();
    const incoming = colleague.getByRole("alertdialog", { name: "Incoming phone call" });
    await expect(incoming).toContainText("1001");
    await incoming.getByRole("button", { name: "Answer" }).click();
    for (const tab of [page, colleague]) await expect.poll(() => heard(tab)).toBe(true);
    await colleague.locator(".mp-active .mc-mini-leave").click();
    for (const tab of [page, colleague]) await expect(tab.locator(".mp-active")).toHaveCount(0);

    await colleague.getByRole("button", { name: "Extension 1001" }).click();
    await colleague.getByRole("button", { name: "Call 1001" }).click();
    const callback = page.getByRole("alertdialog", { name: "Incoming phone call" });
    await expect(callback).toContainText("4321");
    await callback.getByRole("button", { name: "Answer" }).click();
    for (const tab of [page, colleague]) {
      await expect(tab.locator(".mp-active [role=timer]")).toBeVisible();
      await expect.poll(() => heard(tab)).toBe(true);
    }
    expect((await post(page, "account/sample-access", { ...access, action: "revoke" })).ok()).toBe(true);
    await expect(page.locator(".mp-active")).toHaveCount(0);
    await expect(extension).toBeDisabled();
    await expect(page.locator(".mp-self")).toContainText("1001");

    await page.goto(origin + "/#/admin/p/organization.users");
    const ari = page.getByRole("row").filter({ hasText: "Ari Feld" });
    await ari.getByRole("button", { name: "Set up permanent access" }).click();
    const invite = page.getByRole("dialog", { name: /Activation code for Ari Feld/ });
    await invite.getByLabel("Email", { exact: true }).fill("ari@example.com");
    await invite.getByRole("button", { name: "Generate activation code" }).click();
    await colleague.goto(await invite.getByLabel("Activation link", { exact: true }).inputValue());
    await expect(colleague.getByRole("heading", { name: "Activate Analytical Engines account" })).toBeVisible();
    const usePassword = colleague.getByRole("button", { name: "Use a password instead" });
    if (await usePassword.isVisible()) await usePassword.click();
    const password = crypto.randomUUID();
    await colleague.getByLabel("Create a password").fill(password);
    await colleague.getByLabel("Confirm", { exact: true }).fill(password);
    await colleague.getByRole("button", { name: "Activate account" }).click();
    await expect(colleague).toHaveURL(origin + "/#/onboarding");
    await request("organization.starterpack.remove", { packId: installed.packId });
    await expect.poll(async () => (await request("rtc.phone.settings")).extensions).toEqual([
      { user: team.memberIds[10], number: "4321" }, { user: principal.user.id, number: "1001" },
    ]);
    await page.goto(origin + "/#/admin/p/rtc.settings");
    await expect(employee.getByRole("textbox")).toHaveValue("4321");
    await expect(employee.getByRole("button", { name: /External lines for Ari Feld/ })).toBeEnabled();
    expect((await request("rtc.phone.settings")).lines).toEqual([]);
  } finally {
    await colleague.close();
    await server.stop();
  }
});

test("PEO-002 and PHAT-03 · the directory card calls only the displayed extension and keeps the current page", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Ada Lovelace", "Grace Hopper");
  const [owner, ada, grace] = pages;
  const settings = () => call<Settings>(owner, "rtc.phone.settings");
  const initial = await settings();
  const from = { user: await sessionUserId(owner), number: "1001" };
  const to = { user: await sessionUserId(ada), number: "1002" };
  const other = await sessionUserId(grace);
  const profile = { enabled: true, extensions: [from, to], lines: [], retention: 90 };
  const directory = "#/admin/p/organization.users";
  const open = async (name: string) => {
    const person = owner.getByRole("row", { name }).locator(".og-person .pc-face");
    await person.locator(".pp-avatar").hover();
    const card = person.getByRole("dialog");
    await expect(card).toBeInViewport();
    return card;
  };
  try {
    expect(initial.lines).toHaveLength(0);
    await call(owner, "rtc.phone.configure", { ...profile, revision: initial.revision });
    for (const page of [owner, ada]) {
      await setAccountLanguage(page, "en-US");
      await measureAudio(page);
    }
    await visit(ada, "#/meet/calls");
    await expect(ada.locator(".mp-info")).toContainText("1002");
    await visit(owner, directory);
    const own = await open("Hedy Lamarr");
    await expect(own).toContainText("Extension: 1001");
    await expect(own.getByRole("button", { name: /Call extension/ })).toHaveCount(0);
    await owner.mouse.move(1, 1);
    await expect(own).toBeHidden();
    const unassigned = await open("Grace Hopper");
    await expect(unassigned).toContainText("grace@example.com");
    await expect(unassigned).not.toContainText("Extension:");
    await owner.mouse.move(1, 1);
    await expect(unassigned).toBeHidden();

    let attempts = 0;
    owner.on("request", request => { if (request.url().endsWith("/rtc.phone.prepare")) attempts++; });
    for (const pack of ["slack", "google"]) {
      const chinese = pack === "slack";
      await setAccountLanguage(owner, chinese ? "zh-CN" : "en-US");
      await visit(owner, `?pack=${pack}${directory}`);
      for (const width of [390, 1440]) {
        await owner.setViewportSize({ width, height: 844 });
        const profileCard = await open("Ada Lovelace");
        const button = profileCard.getByRole("button", { name: chinese ? "从 1001 拨打分机 1002" : "Call extension 1002 from 1001" });
        await expect(profileCard).toContainText(chinese ? "分机号：1002" : "Extension: 1002");
        await expect(button).toBeInViewport({ ratio: 1 });
        await button.hover();
        for (const theme of ["dark", "light"]) {
          await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
          await expectContrast(button, 3);
          await expectContrast(profileCard.getByText("1002", { exact: true }));
          if (screenshots) await profileCard.screenshot({ path: `${screenshots}/card-${pack}-${width}-${theme}.png`, animations: "disabled" });
        }
        await owner.mouse.move(1, 1);
        await expect(profileCard).toBeHidden();
      }
    }
    expect(attempts).toBe(0);
    const card = await open("Ada Lovelace");
    const dial = card.getByRole("button", { name: "Call extension 1002 from 1001" });
    // Reassign after activation but before the server resolves the displayed number.
    await owner.route("**/capabilities/rtc.phone.prepare", async route => {
      await call(owner, "rtc.phone.configure", { ...profile, extensions: [from, { ...to, user: other }], revision: (await settings()).revision });
      await route.continue();
    }, { times: 1 });
    await dial.click();
    await expect(owner.getByRole("status").filter({ hasText: "This extension is no longer available" })).toBeVisible();
    await expect(dial).toHaveCount(0);
    expect((await call<{ call?: unknown }>(grace, "rtc.phone.status")).call).toBeUndefined();
    await call(owner, "rtc.phone.configure", { ...profile, revision: (await settings()).revision });
    await expect(dial).toBeEnabled();
    await dial.press("Enter");
    const incoming = ada.getByRole("alertdialog", { name: "Incoming phone call" });
    await expect(incoming).toContainText("1001");
    await incoming.getByRole("button", { name: "Answer" }).click();
    for (const page of [owner, ada]) await expect.poll(() => heard(page)).toBe(true);
    expect(attempts).toBe(2);
    expect(owner.url()).toContain(directory);
    await expect(dial).toBeDisabled();
    await owner.keyboard.press("Escape");
    await owner.locator(".mp-dock .mc-mini-leave").click();
    await expect(ada.locator(".mp-active")).toHaveCount(0);
  } finally {
    if (!initial.lines.length) await call(owner, "rtc.phone.configure", { ...profile, enabled: false, extensions: [], revision: (await settings()).revision });
    await closeAccounts(pages);
  }
});

test("PHAT-08 and PHAT-11 · office IP line, PCMA audio, pause drains the active call, emergency stop releases it", async ({ browser }) => {
  test.skip(process.env.WORKSPACE_PHONE_SIP_BIND !== "127.0.0.1:16576" || process.env.WORKSPACE_PHONE_HOSTS !== "127.0.0.1:16577", "Local SIP fixture only");
  const pages = await prepareAccounts(browser);
  const [owner] = pages;
  const get = () => call<Settings>(owner, "rtc.phone.settings");
  const original = await get();
  const peer = await openPhonePeer(16577, 16576, true);
  const user = await sessionUserId(owner);
  const profile = { enabled: true, extensions: [{ user, number: "1001" }], retention: 90 };
  try {
    expect(original.lines).toHaveLength(0);
    const line = { id: "", name: "Office", provider: "sip", office: true, server: "127.0.0.1:16577", number: "301", auth: "ip",
      transport: "udp", codec: "auto", pcma: false, username: "", callers: [user], prefixes: ["20"], recipient: "", peers: [], paused: false,
      concurrency: 1, maxMinutes: 2 };
    await call(owner, "rtc.phone.configure", { ...profile, revision: original.revision, lines: [line] });
    await measureAudio(owner);
    await visit(owner, "#/meet/calls");
    await owner.locator(".mh-calls-input input").fill("204");
    await expect(owner.locator(".mp-preview")).toContainText("301");
    await owner.getByRole("button", { name: "Call 204" }).click();
    await expect.poll(() => heard(owner)).toBe(true);
    expect(peer.evidence.invites).toBe(1);
    expect(peer.evidence.registered).toBe(0);
    expect(peer.evidence.challenges).toBe(0);
    await capture(owner, "office");
    for (const pt of [9, 111] as const) {
      await owner.locator(".mp-active .mc-mini-leave").click();
      await expect(owner.locator(".mp-active")).toHaveCount(0);
      peer.acceptAudio(pt);
      const before = peer.evidence.audio;
      await owner.locator(".mh-calls-input input").fill("204");
      await owner.getByRole("button", { name: "Call 204" }).click();
      await expect.poll(() => peer.evidence.audio).toBeGreaterThan(before + 10);
      await expect.poll(() => heard(owner)).toBe(true);
    }
    expect(peer.evidence.invites).toBe(3);
    await owner.evaluate(() => { location.hash = "#/admin/p/rtc.settings"; });
    const panel = owner.locator(".bp-phone");
    await panel.getByRole("button", { name: "Pause", exact: true }).click();
    await expect(panel.locator(".bp-line")).toContainText("Paused");
    const audio = peer.evidence.audio;
    await expect.poll(() => peer.evidence.audio).toBeGreaterThan(audio + 10);
    await panel.locator("summary").click();
    await panel.getByRole("button", { name: "Disable business phone and end all phone calls" }).click();
    await panel.getByRole("button", { name: "Confirm and hang up" }).click();
    await expect.poll(() => peer.evidence.released).toBe(3);
    await expect(owner.locator(".mc-mini")).toHaveCount(0);
    expect((await get()).enabled).toBe(false);
  } finally {
    if (!original.lines.length) await call(owner, "rtc.phone.configure", { ...profile, enabled: false, lines: [], revision: (await get()).revision });
    peer.close();
    await closeAccounts(pages);
  }
});

test("PHAT-02 · keypad geometry, contact suggestions and touch shortcuts in both packs", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Ada Lovelace");
  const [owner, member] = pages;
  const settings = () => call<Settings>(owner, "rtc.phone.settings");
  const initial = await settings();
  try {
    expect(initial.lines).toHaveLength(0);
    const extensions = [{ user: await sessionUserId(owner), number: "1001" }, { user: await sessionUserId(member), number: "1002" }];
    await call(owner, "rtc.phone.configure", { enabled: true, extensions, lines: [], retention: 90, revision: initial.revision });
    await setAccountLanguage(owner, "zh-CN");
    await setAccountLanguage(member, "zh-CN");
    await visit(member, "#/meet/calls");
    for (const [full, value] of [["Grace Hopper", "+12025550144"], ["Alan Turing", "+12025550148"]]) {
      await call(owner, "contacts.contact.create", { contact: { name: { full }, phones: [{ value, kind: "work" }] } });
    }
    const field = owner.locator(".mp-readout input");
    const key = (digit: string) => owner.locator(".mp-keys").getByRole("button", { name: digit, exact: true });
    const dial = owner.locator(".mp-dial .mp-call");
    const erase = owner.locator(".mp-backspace");
    for (const pack of ["google", "slack"]) {
      await visit(owner, `?pack=${pack}#/meet/calls`);
      await owner.locator(".mp-toggle").click();
      await expect(field).toBeFocused();
      await expect(dial).toBeDisabled();
      if (pack === "google") await capture(owner, "empty");
      await owner.setViewportSize({ width: 390, height: 844 });
      const position = await key("2").boundingBox();
      await key("1").click();
      await owner.locator(".mp-match").filter({ hasText: "Ada Lovelace" }).click();
      await expect(field).toHaveValue("1002");
      await expect(dial).toBeEnabled();
      expect(await key("2").boundingBox()).toEqual(position);
      for (const theme of ["light", "dark"]) {
        await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
        await expectContrast(key("2").locator(".mp-digit"));
        await expectContrast(key("2").locator(".mp-letters"));
        await expectContrast(dial, 3);
        await expectContrast(erase, 3);
        await key("2").hover();
        await expectContrast(key("2").locator(".mp-letters"));
        await capture(owner, `dial-${pack}-${theme}`);
        if (screenshots) {
          await owner.setViewportSize({ width: 1440, height: 940 });
          await capture(owner, `desktop-dial-${pack}-${theme}`);
          await owner.setViewportSize({ width: 390, height: 844 });
        }
      }
      await expect(member.getByRole("alertdialog")).toHaveCount(0);
      await dial.click();
      await member.getByRole("button", { name: "接听", exact: true }).click();
      await expect(owner.locator(".mp-active [role=timer]")).toBeVisible();
      const end = owner.locator(".mp-tools .mc-mini-leave");
      for (const theme of ["light", "dark"]) {
        await owner.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
        await expectContrast(owner.locator(".mp-party h2"));
        await expectContrast(owner.locator(".mp-party p"));
        await expectContrast(end);
        await expectContrast(end.locator("span"), 3);
        await expect(end).toBeInViewport({ ratio: 1 });
        await capture(owner, `call-${pack}-${theme}`);
        if (screenshots) {
          await owner.setViewportSize({ width: 1440, height: 940 });
          await capture(owner, `desktop-${pack}-${theme}`);
          await owner.setViewportSize({ width: 390, height: 844 });
        }
      }
      await end.click();
      await expect(member.locator(".mp-active")).toHaveCount(0);
      await expect(field).toHaveValue("1002");
      await owner.evaluate(() => { document.documentElement.dataset.theme = "light"; });
      await erase.click();
      await expect(field).toHaveValue("100");
      await erase.click({ delay: 620 });
      await expect(field).toHaveValue("");
      await expect(erase).toHaveCount(0);
      await key("0").click({ delay: 620 });
      await expect(field).toHaveValue("+");
      await owner.keyboard.type("12025550");
      await expect(owner.locator(".mp-more")).toBeVisible();
      expect(await key("2").boundingBox()).toEqual(position);
      if (pack === "google") await capture(owner, "suggestions");
      await owner.locator(".mp-more").click();
      await owner.locator(".mp-match").filter({ hasText: "Grace Hopper" }).click();
      await expect(field).toHaveValue("+12025550144");
      await expect(dial).toBeDisabled();
      await owner.setViewportSize({ width: 320, height: 640 });
      await expect(dial).toBeInViewport({ ratio: 1 });
      const size = await key("2").boundingBox();
      expect(size?.width).toEqual(size?.height);
      expect(size?.width).toBeGreaterThanOrEqual(44);
      expect(await field.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      await field.press("Escape");
      await expect(owner.locator(".mp-toggle")).toBeFocused();
      await expect(owner.locator(".mh-calls-input input")).toHaveValue("+12025550144");
      expect((await call<{ call?: unknown }>(owner, "rtc.phone.status", { device: crypto.randomUUID() })).call).toBeUndefined();
      await owner.setViewportSize({ width: 1440, height: 940 });
    }
  } finally {
    if (!initial.lines.length) await call(owner, "rtc.phone.configure", {
      enabled: initial.enabled, extensions: initial.extensions, lines: [], retention: initial.retention, revision: (await settings()).revision,
    });
    await closeAccounts(pages);
  }
});
