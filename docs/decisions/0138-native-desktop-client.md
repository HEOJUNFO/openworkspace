# 0138 A native desktop client, in this repository, signed in as the person

Date: 2026-12-23. Status: proposed. Changes [decision 0013](0013-clients.md), item 3, for the desktop, [decision 0015](0015-calls-meetings-and-minutes.md), item 4, for the desktop, and moves the native desktop client of [decision 0073](0073-business-plus-scope.md) out of "Later". Phones stay as those records say.

## Context

The workspace runs in a browser tab. A tab cannot keep a folder of the computer in step with Drive, stay reachable while it is closed, share the sound of the computer on every system, or let the Workspace Agent work on the computer's own files. People also expect a workspace they use all day to start with the computer and to stay fast with many conversations and calls open.

Decision 0013 put native apps in repositories of their own, signed in as apps by OAuth. Two findings speak against that for the desktop:

- Its screens follow the page's closely: the same capabilities, messages, colors and call protocol. In a second repository each of them is copied and falls behind; here one pull request changes both sides and the same checks hold them together.
- A call an app makes carries `context.delegation`. More than 200 places in the server read it and rightly refuse a program what only a person does: mentioning one's own agent in a private conversation, answering an approval, hosting a meeting, reading captions. A person at their own computer is not a program acting for them. Making exceptions in each place would weaken the rule for the programs it is meant for.

## Decision

1. **`apps/desktop` is a part of this repository, written in Rust with GPUI, for macOS, Windows and Linux.** It is a second place, beside `engines/`, where code is not TypeScript, for the reason given in [decision 0001](0001-stack.md): native speed, and the system's own interfaces. It is a Cargo workspace of its own with its own lockfile, so that it neither slows the page's checks nor shares versions with the engines, and it follows the rules of [decision 0019](0019-licenses.md) and [decision 0005](0005-public-releases-only.md) for its crates.
2. **It uses the published protocols and nothing else.** It calls capabilities over HTTP, follows the live channel and speaks `open-workspace.rtc`. No capability exists for it alone. What it needs and the server lacks is added for every client.
3. **It is signed in with a session of the person, as a browser is, and not with an app's grant.** Every rule that holds for the person on the page therefore holds in the desktop: permissions, notifications, sign-in requirements, the longest a session lasts, an administrator's sign-out. Programs keep OAuth; what they may do does not change.
4. **The page hands the session over with a one-time code.** A person who is signed in on the page answers "Connect this computer", and the desktop exchanges the code for a session of its own. The code is random, kept as a hash, valid once and for five minutes. Where the desktop asked first, the code is bound to a secret of the desktop with PKCE (RFC 7636) and returns to a loopback address (RFC 8252). Where the person starts from the page, "Open in the desktop app", the link carries the workspace's address and the code, and the desktop shows the address and account and connects only on a click. The new session keeps the time and the way of the sign-in it came from, so that a hand-over neither lengthens a session nor stands in for a second step. An organization can turn hand-overs off.
5. **The address is asked first, and any address works**: a domain or an IP address, with or without a port. `GET /workspace-api/desktop` answers, without signing in, what is there: that it is an Open Workspace, its version, the protocols it speaks and whether people sign in. It names no organization, and whether one allows the desktop is said after signing in. Encryption follows the workspace's own rule; an unencrypted address outside this computer is named as such before connecting.
6. **One arrangement, many colors.** The desktop has one layout of its own. It takes colors, in light and dark, from the palettes of the installed interface packs, and it does not draw a pack's frames.
7. **The interface is drawn natively. A web view shows only what is made of web content**: the Univer editors, Sites, Forms, and mail whose layout ordinary text cannot carry. Such a view is locked to the workspace's address, has no access to the client, and runs no script for mail. An app or page the desktop cannot show opens in the browser.
8. **Calls use Google's WebRTC library through the `libwebrtc` crate of LiveKit's Rust SDK (Apache-2.0), with a negotiation layer of our own** that turns its session descriptions into the parameters of `open-workspace.rtc`, as `mediasoup-client` does in the page. Neither the media service nor the protocol changes. It stands behind an interface of ours. LiveKit's own room protocol is not used. `libmediasoupclient` stays the choice for phones; for a Rust client it would add a second C++ build and a wrapper of our own for the same engine.
   - The prebuilt library that crate downloads contains FFmpeg, under the LGPL, on Windows and Linux. The desktop does not ship it. The project builds the library without it, decodes H.264 with the system's decoder or Cisco's OpenH264 binary, and pins the result by its SHA-256.
   - The engine is confirmed by a trial before the call screens are built on it: nine cameras and a shared screen on an ordinary Windows computer, against the page.
9. **An update comes from the workspace the client is connected to, and is taken only with the project's signature.** A deployment without the internet serves the packages itself; a server can offer an update and cannot make one. Certificates and keys live in the release workflow's secrets and never in the repository. A build by someone else carries their own name and key.
10. **A crash report stays on the computer.** At the next start the client shows what it holds and asks whether to send it.
11. **English and Chinese first.** Texts are ICU messages with the ids and rules of the page's catalogs, so that adding a language adds a file.
12. **What the client keeps on the computer** is a cache and can be thrown away, except files of the sync folder that are not uploaded yet. The session is kept in the system's keychain. Protected files ([decision 0044](0044-protected-files-in-approved-browsers.md)) are never written to it.

### Alternatives

- **The page in Electron or a system web view.** The least work, and it gives none of the reasons above but the sync folder. It would also be a second browser to keep safe.
- **An app's grant with an exception for the desktop.** Any program could register itself under the desktop's name, since native clients hold no secret. The exception would then open to programs what the rule keeps from them.
- **A code typed by hand on both sides.** It is safe and slow; it stays the way in where the browser is on another computer.

## Consequences

- A program on the person's computer that gets them to answer "Connect this computer" holds what the person holds, as one that reads their browser's cookies does. The page therefore names the computer and says so, the connection is recorded in the audit, and the session is listed and ended like any other. A link carrying a code can be taken by another program that registered the same address scheme; the code's short life and single use limit this and do not remove it, which is why the desktop itself starts with PKCE.
- The desktop's text is in Rust and is not read by the checks of the page. It gets checks of its own in its own workflow, on all three systems, so that `pnpm verify` needs no Rust.
- GPUI, its components and the `libwebrtc` crate change quickly and are pinned to exact versions. GPUI draws video directly only on macOS today; the trial decides what Windows and Linux need.
- The packages are DT1 to DT9 in the [roadmap](../roadmap.md#the-desktop-client); the part's own plan is [apps/desktop](../../apps/desktop/README.md).
