# Desktop client: plan

The packages and their order are in the [roadmap](../../docs/roadmap.md#the-desktop-client). This page holds the steps of the package that is being built.

## DT1, the foundation

1. **The contract.** `platform/core/src/desktop.ts`: the routes, `DesktopInfo`, the code's request and answer, the address scheme.
2. **The server.** `GET /workspace-api/desktop` in the host; the code and the exchange in `modules/identity/server/desktop.ts`, with the setting, the event and the audit. DAT-01 to DAT-03 over HTTP on SQLite and PostgreSQL.
3. **The page.** `#/desktop` answers a computer's request; "Open in the desktop app" in the account menu. English and Chinese, light and dark, desktop and phone widths. The page's half of DAT-04.
4. **The client.** `ows-client` with the address, the hand-over and the session, tested against a stand-in server; `ows-desktop` with the first window, colors and texts. The client's half of DAT-04, and DAT-05.
5. **The workflow.** Formatting, lints, tests, licenses and a build on macOS, Windows and Linux, run when `apps/desktop` or a pack's tokens change.

## After DT1

DT2 and DT3 start side by side. DT2 writes its measurements here, with the computer, the versions and the date.
