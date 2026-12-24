# Desktop client

The workspace as an application on macOS, Windows and Linux, in Rust with GPUI.

Technical design: [DESIGN.md](DESIGN.md). Implementation plan: [PLAN.md](PLAN.md). How an app is written: [AGENTS.md](AGENTS.md).

| | |
| --- | --- |
| Work packages | DT1 to DT9, in the [roadmap](../../docs/roadmap.md#the-desktop-client) |
| Read first | [Decision 0138](../../docs/decisions/0138-native-desktop-client.md), [Clients](../../docs/design/clients.md) |
| Depends on | The server's published protocols at run time; the token files of `interfaces/` when it is built. No package of the page or the server |
| Today | DT1 is done, and DT3 to DT9 are in progress. The client finds a workspace, signs the person in through their browser and keeps the session in the system's keychain. It has the shell with search, notices and settings, and every app of the workspace: Workbench, Chat, Mail, Meet, Calendar, To-dos, Drive, Knowledge, Contacts, Groups, Copilot and the Workspace Agent, Approvals, Projects, Flows, Forms, Sites, Notifications and Admin. The editors, sites and forms are shown in web views. Drive's folders can be kept as files on the computer, and calls carry sound, cameras and a shared screen. What an app cannot do here opens in the browser. Web views and calls have run on macOS alone so far. Packages can be built, installed and updated; the project publishes none before it has its signing keys |

## Run it

Rust 1.100.1 is needed, which GPUI 0.3 requires; `rust-toolchain.toml` names it, so rustup installs it by itself.

```bash
cd apps/desktop && cargo run -p ows-desktop
```

`--language zh-CN` and `--look slack.plum:dark` try a language and a palette without changing the system's. The palettes are `google`, `slack`, `slack.slate`, `slack.emerald` and `slack.plum`, each `light` or `dark`. On Linux the packages that [the workflow](../../.github/workflows/desktop.yml) installs are needed to build.

| Check | Command, in `apps/desktop` |
| --- | --- |
| Formatting and lints | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Tests, the window's included, without a screen | `cargo test --workspace --locked` |
| Each step of the window as a picture (macOS and Linux) | `OWS_PICTURES=<directory> cargo test -p ows-desktop -- --ignored pictures` |
| The apps, walked through against a workspace that runs | [The tour](AGENTS.md#the-tour) |
| `ows` against the tests of the command line, in the repository's root | `cargo build -p ows-command` in `apps/desktop`, then `OWS_COMMAND=$PWD/apps/desktop/target/debug/ows node --test apps/cli/src/cli.test.ts` |
| Licenses, advisories and sources | `cargo deny check licenses advisories bans sources` |

## Packages

```bash
pnpm desktop:package --version 1.2.3 --out <directory>
```

It makes the package for the system it runs on, with the `ows` command line inside. The library that carries calls, 110 to 270 MB for each system, is fetched once into `~/.cache/open-workspace` by `node scripts/desktop-webrtc.ts` and compared with the checksum in that script. For a build by hand, set `LK_CUSTOM_WEBRTC` to the folder it prints. Otherwise the build fetches the library itself and checks nothing. Windows needs [NSIS](https://nsis.sourceforge.io), Linux `dpkg-deb`. Without signatures the package works, and the system warns whoever opens it.

`node scripts/test-desktop-package.ts <older> <newer>` installs a package, starts it, uses its command line and lets it update itself, with two folders that `desktop:package` and `desktop:package manifest` made. On Windows and Linux it installs on the computer it runs on, so [the workflow](../../.github/workflows/desktop-package.yml) runs it there. A tour that sits in an installed client takes the pictures of an update (`an_installed_client_updates_itself`).

## Releases

A client takes only updates signed with the key it was built with. Whoever publishes packages, the project or a company with a build of its own, makes that key once:

1. `pnpm desktop:package keys <file>` writes the private key to the file and prints the public one.
2. Put the public key in `apps/desktop/release.pub`, or give it as `OWS_RELEASE_KEY` where packages are built.
3. Keep the private key where releases are signed, with a copy in a safe place. A lost key means that every person installs the next version by hand.
4. After the packages of every system are in one folder, `OWS_RELEASE_SIGNING_KEY="$(cat <file>)" pnpm desktop:package manifest <folder>` describes and signs them.

The project's release workflow does this when the repository's variable `DESKTOP_RELEASES` is `true`, with these secrets:

| Secret | Holds |
| --- | --- |
| `DESKTOP_RELEASE_KEY` | The private key of step 1 |
| `DESKTOP_MACOS_CERTIFICATE`, `DESKTOP_MACOS_CERTIFICATE_PASSWORD` | The Developer ID Application certificate as `.p12` in base64, and its password |
| `DESKTOP_MACOS_IDENTITY` | The certificate's name, as `codesign` takes it |
| `DESKTOP_NOTARY_KEY`, `DESKTOP_NOTARY_KEY_ID`, `DESKTOP_NOTARY_ISSUER` | The App Store Connect key for Apple's notary service |

Windows packages are signed by the command in `OWS_WINDOWS_SIGN`, which the workflow does not set yet: it depends on whether the owner takes a certificate or a signing service.

## Owns

- The windows, menus, notifications and system integration on the three systems
- The session in the system's keychain, and the cache on the computer
- Its own Cargo workspace and lockfile, and its own workflow

## Offers to others

- The address scheme `open-workspace:`, which the page's "Open in the desktop app" uses
- The packages people install, and their signed description, which the server gives out

## Rules

- Rust only here. `apps/desktop` is a Cargo workspace of its own; it shares nothing with `engines/`.
- It calls what every client calls. A capability it lacks is added to its module, for every client.
- It is the person's own session and never an app's grant. It names itself in `User-Agent` as `OpenWorkspaceDesktop/<version>`.
- A web view opens only the workspace's own address and never gets the client's functions.
- A text is a message with an id, in English and Chinese. Colors come from the packs' tokens.
- GPUI, its components and every engine are pinned to exact versions, and each crate's license is one `deny.toml` allows.
- A token, a code, an address with a code, or the content of a message is never written to a log or a crash report.

## Plan

| Step | Delivers | State |
| --- | --- | --- |
| DT1.1 | What an address answers, the hand-over of a session, the page's two ways to it | done |
| DT1.2 | The first window: address, sign-in, the packs' colors, English and Chinese, and the workflow on three systems | done |
| DT3.1 | Types from the server's description, calls, the live channel, the store, uploads and downloads | in progress |
| DT3.2 | The parts every app is drawn with, the shell, search, notices and settings | in progress |
| DT4.1 | Chat | in progress |
| DT4.2 | Mail and Contacts | in progress |
| DT4.3 | Calendar | in progress |
| DT5.1 | Pages in the client: the editors, Sites, Forms and the company home | in progress |
| DT5.2 | Drive and Knowledge | in progress |
| DT6.1 | The engine of the sync folder | in progress |
| DT6.2 | The folder in Settings and in the first run | in progress |
| DT7.1 | Copilot and the Workspace Agent | in progress |
| DT7.2 | Approvals, Projects, Flows and Workbench | in progress |
| DT7.3 | Admin and Groups | in progress |
| DT8.1 | The call and its engine | in progress |
| DT8.2 | Meet around the call | in progress |
| DT9.1 | The download on the page, packages for the three systems, updates from the workspace, reports of an unexpected end, and what the client changes on the computer | in progress |
| DT9.2 | Signed releases, and the whole client accepted on the three systems | planned |

Set a step's state here when it is merged (`planned`, `in progress`, `done`), and keep the "Today" line true.
