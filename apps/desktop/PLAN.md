# Desktop client: plan

The packages and their order are in the [roadmap](../../docs/roadmap.md#the-desktop-client). This page holds the steps of the package that is being built.

## DT1, the foundation

1. **The contract.** `platform/core/src/desktop.ts`: the routes, `DesktopInfo`, the code's request and answer, the address scheme.
2. **The server.** `GET /workspace-api/desktop` in the host; the code and the exchange in `modules/identity/server/desktop.ts`, with the setting, the event and the audit. DAT-01 to DAT-03 over HTTP on SQLite and PostgreSQL.
3. **The page.** `#/desktop` answers a computer's request; "Open in the desktop app" in the account menu. English and Chinese, light and dark, desktop and phone widths. The page's half of DAT-04.
4. **The client.** `ows-client` with the address, the hand-over and the session, tested against a stand-in server; `ows-desktop` with the first window, colors and texts. The client's half of DAT-04, and DAT-05.
5. **The workflow.** Formatting, lints, tests, licenses and a build on macOS, Windows and Linux, run when `apps/desktop` or a pack's tokens change.

## DT3, the shell

1. **Calls.** `ows-api` from the server's description, with `pnpm desktop:api`; `ows-client` with calls, refusals, the live channel, the store, uploads and downloads, tested against a stand-in server. The client's half of DAT-09 and DAT-10.
2. **The shell.** `ows-ui` with the packs' colors, texts, times, faces, parts and the tour; `ows-shell` with the bar, the rail, going from place to place, search, notices and settings; the first run leads into it. DAT-09 to DAT-11.
3. **The first app.** To-dos, as the example the others follow, and [the guide](AGENTS.md) for them.

## DT4, communication

1. **Chat.** Conversations, messages, threads, files, search, and what is written without a connection. DAT-12.
2. **Mail and Contacts.** DAT-13, and the address book of DAT-14.
3. **Calendar.** With what it shares with To-dos. DAT-14.

## DT5, files

1. **Pages in the client.** `ows-web`, and the apps `files`, `forms`, `sites` and the company home that show them. DAT-15 for the editors, DAT-16.
2. **Drive and Knowledge.** The rest of DAT-15.

## DT6, the sync folder

1. **The engine.** `ows-sync`: what both sides last agreed on, the rules for every combination, and each step made so that it can be broken off. Storms of random changes and breaks test it. DAT-17 to DAT-19.
2. **The folder of a person.** `apps/sync`: choosing it, what is kept in it, what waits and what went wrong, in Settings and in the first run.

## DT7, the agent, work and administration

1. **Copilot and the Workspace Agent.** DAT-20.
2. **Approvals, Projects, Flows and Workbench.** DAT-21.
3. **Admin and Groups.** DAT-22.

## DT8, calls and Meet

1. **The call.** `ows-calls` speaks `open-workspace.rtc` and `ows-engine` holds the library behind an interface of ours; the window of a call. DAT-23, DAT-24.
2. **Meet.** Meetings before, during and after the call. DAT-25.

## DT9, the release

1. **Installed and kept up to date.** The contract of the release and the report in `platform/core/src/desktop.ts`, given out and taken by the server; "Get the desktop app" on the page; `ows-computer`; the packages, and the workflow that installs each one and lets it update itself. It needs nothing of DT4 to DT8, so it is built beside them. DAT-26 to DAT-28 with a key made for the test.
2. **Published.** With the owner's keys: signed packages in the project's release and their description in the server's. The whole client is walked through on the three systems.

## After DT1

DT2 and DT3 start side by side. DT2 writes its measurements here, with the computer, the versions and the date.
