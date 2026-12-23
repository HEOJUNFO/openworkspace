import { defineConfig } from "@playwright/test";
import { resolve } from "node:path";

// One accounts server and a loopback SIP peer. Deliberately isolate this from
// the normal suite so it cannot publish test lines on a developer's installation.
const origin = "http://127.0.0.1:16573";
const server = "http://127.0.0.1:16574";
const issuer = "http://127.0.0.1:16575";
const windows = process.platform === "win32";
const phone = {
  WORKSPACE_TESTING: "1",
  WORKSPACE_PHONE_BINARY: resolve("services/phone/target/release/open-workspace-phone" + (windows ? ".exe" : "")),
  WORKSPACE_PHONE_SIP_BIND: "127.0.0.1:16576",
  WORKSPACE_PHONE_HOSTS: "127.0.0.1:16577",
  WORKSPACE_PHONE_SOURCES: "127.0.0.1/32",
  WORKSPACE_PHONE_MEDIA: "127.0.0.1/32",
  WORKSPACE_PHONE_PUBLIC_IP: "127.0.0.1",
};
Object.assign(process.env, phone, { PLAYWRIGHT_ACCOUNTS_PREVIEW_PORT: "16573" });

export default defineConfig({
  testDir: "./tests",
  testMatch: "phone.spec.ts",
  workers: 1,
  timeout: 150_000,
  expect: { timeout: 18000 },
  reporter: "list",
  use: { channel: process.env.PLAYWRIGHT_CHANNEL || undefined, viewport: { width: 1440, height: 940 }, screenshot: "only-on-failure" },
  webServer: [
    { command: "node tests/support/oidc-provider.mjs", env: { PORT: "16575" }, url: issuer + "/.well-known/openid-configuration" },
    {
      command: windows ? "pnpm --silent admin:first hedy@example.com > NUL 2>&1 & pnpm serve" :
        "pnpm --silent admin:first hedy@example.com > /dev/null 2>&1 && pnpm serve",
      env: {
        ...phone, PORT: "16574", WORKSPACE_DATA: ".data/phone-test-" + process.pid, WORKSPACE_AUTH: "accounts", WORKSPACE_URL: origin,
        WORKSPACE_DATABASE: "sqlite", WORKSPACE_DATABASE_URL: "", WORKSPACE_SITES_ORIGIN: "http://localhost:16574",
        WORKSPACE_OIDC_ISSUER: issuer, WORKSPACE_OIDC_CLIENT_ID: "workspace", WORKSPACE_OIDC_CLIENT_SECRET: "only-for-tests",
        WORKSPACE_OIDC_NAME: "Test directory", WORKSPACE_OIDC_DOMAINS: "example.com",
      },
      timeout: 180_000,
      url: server + "/workspace-api/server",
    },
    { command: "pnpm preview --host 127.0.0.1 --port 16573 --strictPort", env: { WORKSPACE_SERVER: server }, url: origin },
  ],
});
