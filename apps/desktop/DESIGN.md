# Desktop client: design

The choices and their reasons are in [decision 0138](../../docs/decisions/0138-native-desktop-client.md). This page says how they are built.

## Crates

| Crate | Holds | May depend on |
| --- | --- | --- |
| `ows-api` | The types of the capabilities the client calls, made from the server's description when it is built | nothing of ours |
| `ows-client` | The address, the hand-over, the session, calls, the live channel, moving files and the store on the computer. No interface | `ows-api` |
| `ows-ui` | What every app is drawn with and works through: colors, texts, times, faces, fields for people, parts, routes, the workspace, and the tour that tests drive | `ows-api`, `ows-client` |
| `ows-computer` | What the client does to the computer it is installed on: one client at a time, starting with the computer, the command line, reports of an unexpected end, and updates. No interface | `ows-client` |
| `ows-command` in `command/` | The command line `ows`, a program of its own beside the client | `ows-client` |
| `ows-web` in `web/` | What is made of web content: a place of the workspace's page, and given text with a layout of its own | `ows-client`, `ows-ui`; the shell only in its tests |
| `ows-sync` in `sync/` | The sync folder: what both sides have, what follows from it, and carrying it out without losing anything. No interface | `ows-api`, `ows-client` |
| `ows-calls` in `calls/` | A call without a window: signaling, the negotiation of formats and connections, and this device's part. What captures, encodes and plays is a trait | `ows-client` |
| `ows-engine` in `engine/` | That trait on Google's WebRTC library, as the crate `libwebrtc` brings it. Nothing of the library is known outside | `ows-calls` |
| `ows-shell` | The window around the apps: the bar, the rail, search, notices, settings, and the way from place to place | `ows-api`, `ows-client`, `ows-ui`, `ows-computer` |
| `ows-<app>` in `apps/` | One app each | `ows-ui`, `ows-api`, `ows-client`; the shell only in its tests |
| `ows-desktop` | The program: the first run, the window, the system's integration, the list of apps | all of them |

The sync folder and the calls know no window, so that their tests run without a screen, a camera or a network. [AGENTS.md](AGENTS.md) says how an app is written.

## Finding a workspace

A person types a domain or an IP address, with or without a scheme and a port. The client asks `GET /workspace-api/desktop` there and gets a `DesktopInfo` ([contract](../../platform/core/src/desktop.ts)):

- Without a scheme it asks over HTTPS. It asks over HTTP by itself only for this computer (`localhost`, `127.0.0.1`, `[::1]`). For any other address it says that the connection would not be encrypted, and asks over HTTP when the person chooses so.
- It follows no redirect to another host, and it takes an answer only when `product` is `open-workspace`.
- A certificate the system does not trust is refused. The message names the address and sends the person to whoever runs the workspace, who enrolls computers with `ows https enroll`. There is no "continue anyway".
- `desktop` is the version of what the client relies on. A client that does not speak it says which side is older.

## Handing the session over

Both ways end in the same call, and in a session of the desktop's own.

**The desktop asks.** It makes a secret and a state, listens on a free port of `127.0.0.1`, and opens `<origin>/#/desktop?challenge=…&state=…&port=…&device=…` in the browser. The page has the person sign in where they are not, then shows the account, the organization, the computer's name and what connecting means. Connect answers with a code and sends the browser to `http://127.0.0.1:<port>/connected?code=…&state=…`. Cancel sends it there with `error=declined`. The desktop checks the state, sends the browser back to `<origin>/#/desktop?ended=connected` or `ended=declined`, where the page says that it can be closed, and exchanges the code with its secret.

**The page asks.** "Open in the desktop app" makes a code that is bound to no secret, and opens `open-workspace://connect?server=…&account=…&code=…&open=…`. The desktop shows the address and the account, says so where the address is not encrypted, and sends nothing before the person clicks. Anyone can write such a link: one whose code leads to another account than it names connects nothing. A desktop that is connected to that address already drops the code and opens the place; one that moves to another workspace is signed out of the first. The account menu offers it in a browser that has connected a desktop before, and "Get the desktop app" to everyone on a computer the client runs on.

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

## Calls

The client calls capabilities, as programs do: `POST /workspace-api/capabilities/<id>`, with the session's cookie. There is no hand-written list of their shapes. `api/used/<module>.txt` names the ones the client calls; `pnpm desktop:api` takes their schemas out of the server's OpenAPI description into `api/schema/`, and `build.rs` writes a type for each. A capability that changes shows itself in the review as a changed file, and in the build where the client reads what is no longer there. `pnpm desktop:api --check` refuses a schema that is out of date.

- A type is named after its capability and the field it is in, `drive::file_search::File`, so that no name depends on what else the client calls. An object that several capabilities of a module answer is one type under each of their names. Alternatives become one type with every field of them. Where a list may hold an id in place of the object, it is `OrId<T>`.
- In an input, a field left out keeps what is there and `null` takes it away: `Option<Option<T>>` tells the two apart.
- A refusal carries the server's message in the person's language, and the code and details an app reacts to. "Nobody is signed in" ends the session, whoever asked.

**The live channel** is the page's own: a WebSocket at `/workspace-api/live`, one for the client. It resumes where it left off, and tells the apps to read again where it cannot. Events are hints: an app reads what it shows again, by the same rules as at first.

**The store** is one SQLite file per computer: the last answers of what was read, by account, so that the client opens with what was there and then takes what is new, and shows it while the workspace cannot be reached. Signing out empties it. What the person wrote and could not send is kept by the app that sends it.

## The shell

One arrangement (decision 0138, item 6): a bar over the whole window with back, forward, search, the connection, the bell and the person; a rail of apps with their names; an app's own list beside it; and its content. "All apps" lists every app the organization has on. An app that this version does not draw opens in the browser.

- **Places are the page's addresses.** `#/chat/c/<id>` means the same in a notification, a search result, a message and a link from the browser. The shell gives it to the app that takes its first part, and to the browser where none does.
- **Search** (Command or Control with K) finds apps and commands on the computer at once, and people, chat, files and mail in the workspace as the person may read them.
- **Notices** are the workspace's own list: who is told what, and when it is quiet, is the server's decision. In front, a new one shows in the window; behind, as the system's own notification. Which apps notify is the same setting as on the page.
- **A new computer.** After the first sign-in one page offers what is worth setting up here: starting with the computer, the command line where it can be installed, and what the apps add with `SetupPart` in `ows-ui`, which today are the sync folder and the Workspace Agent. Skip is as large as Done. Everything on it can be found again in Settings or in the app, and it is shown once.
- **An app in reach.** What goes on while another app is open, such as a call, is drawn by its app over every page (`workspace::over`).
- **Settings** hold the palette, light or dark or the system's, the language, notifications, and the account with signing out.

## Pages in the client

`ows-web` shows what is made of web content ([decision 0140](../../docs/decisions/0140-web-views-in-the-desktop-client.md)): `WebPage`, a place of the workspace's own page for the editors, Sites, Forms and the company home, and `WebText`, given text such as a complex mail. macOS is in `mac/`, Windows and Linux in `other.rs`.

- **Files** open in tabs. Four stay awake; one that was not looked at longest saves and is put to sleep, and comes back where it was.
- **Beneath the client on macOS.** Elsewhere the view covers the client and is hidden while a menu, a dialog or the search lies over it.
- **Mail** draws most letters itself. One with a layout of its own shows its words first, and "Show the layout" opens it over the conversation: in the midst of what scrolls, a web view would keep the wheel to itself. It gets the pictures that are here as data and fetches nothing.
- **Before the client goes**, `offer::leave` in `ows-ui` asks everything that was registered with `before_leaving`. Closing the window, quitting, taking an update and signing out go through it.
- **Offers.** An app that is there for some people alone, as the company home, names the capability that answers it (`offer::asks`). The shell asks before it lists the app, and starts on it where the answer says so.

## On the computer

- **One client.** The first one locks a file in its folder and listens on a free port of `127.0.0.1`; the port and a random key stand in a file only its person reads. A later start hands over the link it was opened with and ends, and the first comes to the front.
- **Closing the window** leaves the client running for notices, on macOS by default as applications do there, and on Windows and Linux when the person turns it on. Quitting ends it.
- **Starting with the computer** and **the command line** are off until the person turns them on, at the first run or in Settings › This computer. Both change only what belongs to the person: a login item of their own (a LaunchAgent, the `Run` key, an autostart entry), and one link in a folder the terminal already looks in. A file of that name which the client did not put there is left alone.
- **The command line** is the `ows` of [apps/cli](../cli/README.md), written again in Rust so that the package needs no Node.js ([decision 0139](../../docs/decisions/0139-command-line-in-rust.md)). It signs in for itself, as a program: the person's session is not handed to scripts. Both keep the sign-in in the same file, so whoever has both signs in once.
  - The commands come from the workspace's catalog, as in `apps/cli`. The help and the media types are one text, which `pnpm desktop:command` writes to `command/src/shared.json` and `pnpm check` compares.
  - The tests of `apps/cli` hold it: `OWS_COMMAND=<program>` runs `apps/cli/src/cli.test.ts` and `tests/cli.spec.ts` against it.
  - What runs a server (`install`, `backup`, `upgrade` and their like) is not in it, and it says which package has it.
- **An unexpected end** writes a report on the computer: the version, the system, the thread and the functions that were running, with the person's folder taken out, at most 16,000 characters. It holds nothing the client showed. The next start shows the whole of it and asks: send it to the workspace, report it to the project, or drop it. `identity.desktop.report` takes it to the server's log and the event `identity.desktop.ended`.

## The sync folder

`ows-sync` keeps folders of Drive that the person chose as ordinary files in one folder of the computer. It compares three states of every entry: what Drive has, what the computer has, and what both last agreed on. The rules are one pure function with a table of all combinations (`decide.rs`).

- **Nothing is lost.** Changed on both sides, a file is kept twice: Drive's version keeps the name, and the computer's becomes a copy beside it whose name says whose it is. An upload compares versions before its last part. The server does not take the expected version with the upload yet, so a save in the moment after that is replaced, and the person is told.
- **Removals** go to the other side's trash. Syncing stops and asks when more than 200 files are gone, or more than 10 that are over half of all, or when a chosen folder, the synced folder or its disk is not there.
- **Every step can break.** What is about to happen is written down before it happens, and a file takes its place in one move. After a break the engine finds out from the bytes themselves what is left to do. Its tests stop it at each step, over a Drive and a file system in memory, in random orders.
- **Documents without bytes**, such as a sheet or a form, stand in the folder as a small `.owlink` file that opens them in the client. The package registers that type on each system, and a file of another workspace says which one it belongs to. A file the person may only view is read-only, and a protected one is listed and never written.
- **Names a system cannot have** are written in a form that reads back to the same name. What cannot be kept here is listed with its reason. Links are never followed, and temporary files are passed over.
- **Told by both sides.** The system's notices of changed files and the workspace's live channel are hints. Both sides are compared whole at the start, after a break and every hour, so a missed hint costs time and no change.
- **Files that are fetched when they are opened** need the system's own way, File Provider on macOS and Cloud Files on Windows, both with signed packages. What touches the disk is behind the trait `Files` for that.

## Calls and meetings

`ows-calls` is the page's side of a call (`modules/meet/client/call`), rule by rule, against the same media server and the same signaling. `ows-engine` gives it devices, encoders and connections. The call goes on while the person works in other apps.

- **The library** is Google's WebRTC, prebuilt by LiveKit and used through its crate `libwebrtc` ([decision 0138](../../docs/decisions/0138-native-desktop-client.md)). `scripts/desktop-webrtc.ts` fetches it and compares its checksum. It adds about 24 MB to the program and 6 to 9 MB to a package.
- **What the program leaves out of it**: FFmpeg, whose license the project does not take, and OpenH264, whose patent fees are paid only for the build its maker hands out. The program defines the functions the library calls them by, so the linker takes neither, and a test looks through the program for both.
- **H.264 where the system has it**, as on a Mac. Nothing on the way converts a picture, so everyone sends a format that each receiving device of the call can show. The server says which those are, and says it again when someone comes or goes.
- **Sharing** goes through the system's own picker on macOS 14 and Wayland, which hands over what the person chose there and nothing else.
- **Without the feature `webrtc`** the client builds without the library. It follows a call then, without sound and pictures.

## Packages and updates

`scripts/desktop-package.ts` makes a package on the system it is for.

| System | Package | Installs | Replaces itself |
| --- | --- | --- | --- |
| macOS | Disk image, signed and notarized | By dragging | Yes: the new bundle is checked, put beside the old one and takes its name |
| Windows | NSIS installer, signed | For the signed-in user, without administrator rights | Yes: the installer runs silently and starts the client |
| Linux | Debian package | Through the package manager | No: Settings leads to the page's download |
| Linux | Archive | By unpacking; the client registers the scheme and its icon at its start | Yes: the folder is replaced |

A package holds the client, `ows` and the licenses of what both are made of, and no runtime. It should stay near 30 MB. That is a goal, and `scripts/desktop-package.ts` prints the size of each package it makes. Measured on 2026-12-24 for macOS on Apple silicon, with the first run, the shell and To-dos: 11.5 MB, of which the client is 38.3 MB and `ows` 4.0 MB before compression; 10.2 MB for Windows; for Linux 16.7 MB as a deb and 24.7 MB as an archive.

A release has a description, `desktop.json`, with each package's name, size and SHA-256, and an Ed25519 signature over its bytes. The server gives both out at `GET /workspace-api/desktop/release` and the packages at `/workspace-api/desktop/packages/<name>`: from `WORKSPACE_DESKTOP_PACKAGES`, or as a redirect to the project's release.

The client asks the workspace it is connected to twenty seconds after its start and every four hours. It takes a description that

1. is signed with the key the client was built with,
2. names the client's product, and
3. has a newer version than its own.

It then fetches the package, compares its size and hash, and waits for the person to restart. A workspace, or whoever stands between, can hold an update back and cannot make one or lead the client back to an old version. A build without a key takes no updates, and says so. The signatures of macOS and Windows are for the package a person fetches by hand; the client itself goes by the description's. The folder of an archive is replaced as a whole, so one that holds a person's own files too is left alone, and the client says why.

TLS stays with `ring`: `aws-lc-rs` offers a post-quantum key exchange and needs CMake and NASM on every computer that builds the client.

## Colors and texts

`build.rs` reads the token files of the installed packs and writes one table of colors per palette and mode. The client knows the packs' roles, not their values. The components of `gpui-component` get these colors by role in `look.rs`; nothing else names a color. Texts are `texts/en.json` and `texts/zh-CN.json`, with the same ids; a test refuses an id that one of them lacks, or whose arguments differ. The first of the system's languages that has texts is used, and English where none has.

Light or dark follows the system until the person chooses. The choice is the computer's, and the language the account's. Times follow the account's time zone and format.

## Acceptance

| Scenario | Given and expected |
| --- | --- |
| DAT-01 | A person connects from a request of the desktop. The desktop's calls are the person's own: an act that is refused to an app acting for them is taken from it |
| DAT-02 | A code works once, within five minutes, and only with the secret it was bound to. A code that is used, late, altered or made for the other way gets the same refusal and starts nothing |
| DAT-03 | A hand-over neither lengthens a session nor stands in for a second step. An administrator's sign-out and `identity.desktopAccess` end the desktop's session at its next call |
| DAT-04 | From the page, at a domain or an IP address with a port, "Open in the desktop app" opens the same place after one click. Before the click nothing is sent to the address the link names |
| DAT-05 | The client builds, starts and shows its first window on macOS, Windows and Linux, in English and in Chinese, in a light and a dark palette |
| DAT-09 | The client calls the capabilities of its list with types made from the description, says a refusal in the person's language, and shows a change made elsewhere without being asked to |
| DAT-10 | With the workspace out of reach, the client opens with what it last read and says that it is not connected; when it is back, what is shown is read again. Signing out leaves nothing on the computer but the sync folder and what the client knows about it, so that no unsent work is lost |
| DAT-11 | The person goes from a notice, a search result and a link to its place and back, by mouse and by keyboard, in English and in Chinese, in light and in dark, and finds the look and language they chose at the next start |
| DAT-12 | Two people write to each other in Chat, one in the client and one on the page: messages, threads, reactions, files, edits and unread counts agree on both sides, and what was typed without a connection is sent when it is back |
| DAT-13 | A person reads, writes, answers and files mail, with drafts, attachments and an undone sending. A mail made of a complex layout runs no script and fetches no picture before they allow it |
| DAT-14 | A person makes, moves and answers an event, in their own time zone and in another, sees when others are free, and finds people in the address book. To-dos of the calendar and of the list are the same |
| DAT-15 | A person finds, uploads, moves, shares and brings back files in Drive. A document, a sheet, a slide, a base and a board open in the client, and what was typed right before closing is in the workspace |
| DAT-16 | Sites, Forms and the company home open in the client. The page inside reaches neither the client nor another address, and a link out of it opens the browser |
| DAT-17 | A person chooses folders of Drive and finds them as ordinary files; nothing else is fetched. What is added, changed, moved or renamed on either side is so on the other, and a moved file keeps its id, its history and its sharing. A transfer that broke off goes on where it ended |
| DAT-18 | When a file changes on both sides, both versions stay: Drive's under its name, the computer's as a copy whose name says so in the person's language, and the person is told. An upload does not finish when Drive has a version this computer has not seen |
| DAT-19 | Nothing is deleted silently. A removal goes to the other side's trash; many at once, or a synced folder that is not there, are asked about first. After a crash at any step, a lost right or signing out, every byte that was written still exists |
| DAT-20 | The Workspace Agent answers in the client and shows what it does, and what needs a yes waits for the person's |
| DAT-21 | A person answers an approval, follows a project, and draws, tries and publishes a flow, by the rules of the page |
| DAT-22 | An administrator finds and changes the settings of the organization. Who is none is not offered them, and the server refuses them |
| DAT-23 | A person calls from the client someone on the page: voice, cameras and a shared screen go both ways, with the layers the page uses |
| DAT-24 | A lost connection comes back without a new call. Changing the microphone, the camera or the loudspeaker does not end it, and leaving frees all three |
| DAT-25 | A person makes, joins and hosts a meeting: the waiting room, hands, captions, recording and the notes, as on the page |
| DAT-26 | On each system a person installs the package, starts it, opens it from the page's link, uses `ows` in a terminal, and takes a newer version. A package or a description that was altered, or is older, is refused, and the client that runs goes on |
| DAT-27 | A workspace without the internet gives out the client and its updates from a folder of the server |
| DAT-28 | After an unexpected end the next start shows the report. Nothing leaves the computer before the person sends it, and it names neither their folder nor what they were reading |

The scenarios of the other packages are written here when their package starts.

## Open

- The project's own signing: a Developer ID and a notary key for macOS, a certificate or a signing service for Windows, and the release key. Until the owner sets them, releases carry no desktop packages ([README](README.md#releases)).
- A notice to the person when a computer was connected, and a list of their own computers on the account page. Until then an administrator lists and ends sessions in Admin › Security › Session control.
- What Windows and Linux need to draw video without converting each picture on the processor. DT2 measures it.
