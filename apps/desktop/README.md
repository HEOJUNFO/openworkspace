# Desktop client

The workspace as an application on macOS, Windows and Linux, in Rust with GPUI.

Technical design: [DESIGN.md](DESIGN.md). Implementation plan: [PLAN.md](PLAN.md). How an app is written: [AGENTS.md](AGENTS.md).

| | |
| --- | --- |
| Work packages | DT1 to DT9, in the [roadmap](../../docs/roadmap.md#the-desktop-client) |
| Read first | [Decision 0138](../../docs/decisions/0138-native-desktop-client.md), [Clients](../../docs/design/clients.md) |
| Depends on | The server's published protocols at run time; the token files of `interfaces/` when it is built. No package of the page or the server |
| Today | DT1 is done and DT3 in progress. The client finds a workspace, signs the person in through their browser and keeps the session in the system's keychain. It has the shell with search, notices and settings, and the first app, To-dos. There is no package to install yet |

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
| Licenses, advisories and sources | `cargo deny check licenses advisories bans sources` |

## Owns

- The windows, menus, notifications and system integration on the three systems
- The session in the system's keychain, and the cache on the computer
- Its own Cargo workspace and lockfile, and its own workflow

## Offers to others

- The address scheme `open-workspace:`, which the page's "Open in the desktop app" uses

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

Set a step's state here when it is merged (`planned`, `in progress`, `done`), and keep the "Today" line true.
