# Desktop client: design

The choices and their reasons are in [decision 0138](../../docs/decisions/0138-native-desktop-client.md). This page says how they are built.

## Crates

| Crate | Holds | May depend on |
| --- | --- | --- |
| `ows-client` | The address, the hand-over, the session and calls to the workspace. No interface | nothing of ours |
| `ows-desktop` | The application: windows, colors, texts, the system's integration | `ows-client` |

DT3 adds the cache and the components, DT6 the sync engine and DT8 the calls, each as a crate that knows no window, so that its tests run without a screen.

## Finding a workspace

A person types a domain or an IP address, with or without a scheme and a port. The client asks `GET /workspace-api/desktop` there and gets a `DesktopInfo` ([contract](../../platform/core/src/desktop.ts)):

- Without a scheme it asks over HTTPS. It asks over HTTP by itself only for this computer (`localhost`, `127.0.0.1`, `[::1]`). For any other address it says that the connection would not be encrypted, and asks over HTTP when the person chooses so.
- It follows no redirect to another host, and it takes an answer only when `product` is `open-workspace`.
- A certificate the system does not trust is refused. The message names the address and sends the person to whoever runs the workspace, who enrolls computers with `ows https enroll`. There is no "continue anyway".
- `desktop` is the version of what the client relies on. A client that does not speak it says which side is older.

## Handing the session over

Both ways end in the same call, and in a session of the desktop's own.

**The desktop asks.** It makes a secret and a state, listens on a free port of `127.0.0.1`, and opens `<origin>/#/desktop?challenge=…&state=…&port=…&device=…` in the browser. The page has the person sign in where they are not, then shows the account, the organization, the computer's name and what connecting means. Connect answers with a code and sends the browser to `http://127.0.0.1:<port>/connected?code=…&state=…`. Cancel sends it there with `error=declined`. The desktop checks the state, sends the browser back to `<origin>/#/desktop?ended=connected` or `ended=declined`, where the page says that it can be closed, and exchanges the code with its secret.

**The page asks.** "Open in the desktop app" makes a code that is bound to no secret, and opens `open-workspace://connect?server=…&code=…&open=…`. The desktop shows the address and connects only when the person clicks. A desktop that is connected to that address already drops the code and opens the place. Until DT9 publishes packages, the account menu offers this only in a browser that has connected a desktop before; DT9 offers it to everyone, beside the download.

| Call | Who | Does |
| --- | --- | --- |
| `GET /workspace-api/desktop` | Anyone | What is at this address |
| `POST /workspace-api/desktop/code` | The page, with the person's session and its own `Origin` | Makes a code, or answers the desktop that the person declined |
| `POST /workspace-api/desktop/session` | The desktop, with the code | Starts its session: the cookie, the person and the organization |

Rules the server holds ([server/desktop.ts](../../modules/identity/server/desktop.ts)):

- A code is 256 random bits, kept as SHA-256, taken once, and refused five minutes after it was made. Everything that is wrong with a code gets one answer.
- A code bound to a challenge needs the secret, and a secret sent for an unbound code is refused, so that neither way can be passed off as the other.
- The answer goes to a loopback address with a port of 1024 or more, or to the desktop's scheme. The server builds it; the page passes no address.
- The session it is made from must still stand when the code is exchanged. The new one keeps its sign-in time, its way of signing in, its end and its organization. A session that still owes a step, or that the set-up link started, makes no code.
- The exchange refuses a request that comes from a browser (`Origin` or `Sec-Fetch-Site`), and gives the token in the cookie alone, so that a script in the page never reads it.
- `identity.desktopAccess` turns the client off for an organization: no code is made or exchanged there, and a request that names itself as the desktop is nobody there from the next call.
- Each connection and each refusal by a person or by policy is in the audit as `identity.desktop.connect`, and a connection is the event `identity.desktop.connected`.

These calls are no capabilities, as signing in is none: a program signs in as itself, with OAuth ([decision 0023](../../docs/decisions/0023-apps-sign-in-with-oauth.md)).

A deployment without accounts has one person and no session. `signIn` is false there and the client connects at once.

## Session

The token is kept in the system's keychain under the workspace's address and sent as the cookie the server named. It goes to that origin alone and follows no redirect. When the server says that nobody is signed in, the client forgets it and shows the page's sign-in again. Signing out calls `POST /workspace-api/sign-out` first.

## Colors and texts

`build.rs` reads the token files of the installed packs and writes one table of colors per palette and mode. The client knows the packs' roles, not their values. The components of `gpui-component` get these colors by role in `look.rs`; nothing else names a color. Texts are `texts/en.json` and `texts/zh-CN.json`, with the same ids; a test refuses an id that one of them lacks, or whose arguments differ. The first of the system's languages that has texts is used, and English where none has.

Light or dark follows the system. DT3 brings the choice of a palette, with the settings that keep it.

## Acceptance

| Scenario | Given and expected |
| --- | --- |
| DAT-01 | A person connects from a request of the desktop. The desktop's calls are the person's own: an act that is refused to an app acting for them is taken from it |
| DAT-02 | A code works once, within five minutes, and only with the secret it was bound to. A code that is used, late, altered or made for the other way gets the same refusal and starts nothing |
| DAT-03 | A hand-over neither lengthens a session nor stands in for a second step. An administrator's sign-out and `identity.desktopAccess` end the desktop's session at its next call |
| DAT-04 | From the page, at a domain or an IP address with a port, "Open in the desktop app" opens the same place after one click. Before the click nothing is sent to the address the link names |
| DAT-05 | The client builds, starts and shows its first window on macOS, Windows and Linux, in English and in Chinese, in a light and a dark palette |

The scenarios of DT2 to DT9 are written here when their package starts.

## Open

- The system learns of `open-workspace:` from an installed package, so the click in the page reaches the client only from DT9 on. The client takes the link already: as an event on macOS, as an argument on Windows and Linux. There a second start must hand its link to the client that runs, which DT9 adds with the packages.
- TLS uses `ring`, which has no post-quantum key exchange; `aws-lc-rs` has one, and needs CMake and NASM to build on Windows. DT9 decides with the packages.
- A notice to the person when a computer was connected, and a list of their own computers on the account page. Until then an administrator lists and ends sessions in Admin › Security › Session control.
- What Windows and Linux need to draw video without converting each picture on the processor. DT2 measures it.
