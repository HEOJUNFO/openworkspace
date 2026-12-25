<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/readme/logo-light.svg" />
  <img src="docs/assets/readme/logo-light.svg" alt="Open Workspace" width="286" />
</picture>

<h1>An agentic workspace for your organization</h1>

<p>
  Open Workspace brings Office, files, communication, meetings, and automation into one place.<br />
  Your team and AI agents work together with shared context and permissions, on your own infrastructure.
</p>

<p><a href="#quick-start">Quick&nbsp;start</a> &nbsp;·&nbsp; <a href="#a-quick-tour">Tour</a> &nbsp;·&nbsp; <a href="#mcp-and-cli-access">MCP&nbsp;&amp;&nbsp;CLI</a> &nbsp;·&nbsp; <a href="#whats-included">What's&nbsp;included</a> &nbsp;·&nbsp; <a href="#documentation">Docs</a></p>

<p><a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-1f2937?style=flat-square" alt="Apache-2.0 License" /></a>&nbsp;<img src="https://img.shields.io/badge/node-%E2%89%A524.7-1f2937?style=flat-square" alt="Node.js 24.7 or later" />&nbsp;<a href="docs/standards.md"><img src="https://img.shields.io/badge/protocols-MCP%20%C2%B7%20A2A%20%C2%B7%20AG--UI-1a73e8?style=flat-square" alt="MCP, A2A, and AG-UI" /></a>&nbsp;<a href="docs/guides/installation.md"><img src="https://img.shields.io/badge/database-SQLite%20%C2%B7%20PostgreSQL-188038?style=flat-square" alt="SQLite and PostgreSQL" /></a></p>

<br />

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/assets/readme/workbench-dark.webp" />
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/readme/workbench-light.webp" />
  <img src="docs/assets/readme/workbench-tour.webp" alt="Maya opens a review email from Workbench, checks slide 2 in Drive, replies in Chat and joins Ivy’s live presentation in Meet." width="100%" />
</picture>

<sub>From Workbench to Meet in 15 seconds. Open the email, check the slides in Drive, then join the call from Chat.</sub>

<p><a href="#run-with-npx">Quick start</a> &nbsp;<code>npx openworkspace.io start</code> &nbsp;·&nbsp; <a href="#build-from-source">Run from source</a></p>

</div>

<br />

## Why we built this

Bringing a teammate or an agent up to speed often means digging through multiple apps to explain things you’ve already discussed and documented.

We built Open Workspace so people and agents can work from the same context.

All apps share a common identity and permission model. Projects bring related files, conversations, meetings, and tasks into one view.

Your organization’s private knowledge base grows as you work. The ontology defines how business objects relate to one another. The knowledge graph records facts and links them to their original sources.

An agent can spot an overdue task, find the relevant discussion, and draft a follow-up before you ask, all within its permissions. You decide what to send.

What your team accepts, rejects, and revises can become a private dataset for evaluating and improving how agents work in your organization.

<p align="center">
  <img src="docs/assets/readme/illustration-knowledge-cycle.webp" alt="Workspace updates feed the search index and the knowledge graph. An agent retrieves authorized sources and prepares a draft for you to review." width="680" />
</p>

**Your workspace, your data, your choice of models.**

Self-host Open Workspace, connect your own models or external agents, or run it without AI entirely.

---

## A quick tour

### Projects give people and agents shared context

Each [project](modules/projects/README.md) is a focused view of your workspace. It brings together files, conversations, tasks, calendar events, and [approvals](modules/approvals/README.md). Everything stays in its original app, with its existing permissions.

These connections form a subgraph of your workspace’s knowledge graph. You and your agents can work from the same project context, trace decisions back to their sources, track progress, and [prepare reports](docs/guides/trial-and-demo.md).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/readme/projects-source-still.webp" />
    <img src="docs/assets/readme/projects-source.webp" alt="Maya opens the Atlas project's relationship graph, selects the legacy API discussion, and follows Open source to Noah's original message in Chat." width="100%" />
  </picture>
  <br /><sub>When can we retire the old API? Follow the link from the project to the exact message in Chat.</sub>
</p>

<details>
<summary>Track milestones and dependencies on the Gantt chart</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/projects-gantt-dark.webp" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/readme/projects-gantt-light.webp" />
    <img src="docs/assets/readme/projects-gantt-light.webp" alt="Project Gantt schedule with milestones, dependencies, deadlines, and linked approvals" width="100%" />
  </picture>
</p>

</details>

### Seven Office editors, powered by Univer

Docs, pageless Smart Docs, Sheets, Slides, Smart Tables, Whiteboards, and PDFs all run natively inside the workspace on the [Univer Office SDK](https://github.com/dream-num/univer). Real-time collaboration, threaded comments, version history, private document worktrees, and `.docx` / `.xlsx` / `.pptx` / `.pdf` import and export work out of the box.

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/readme/office-sheets.webp" alt="Univer Sheets running a sales performance model with live charts and attainment calculations" width="100%" />
      <br /><sub><strong>Sheets</strong> — formulas, charts, conditional formatting, and Excel interop</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/readme/office-smart-tables.webp" alt="Smart Tables cash collection dashboard with KPI cards, bar charts, and donut charts" width="100%" />
      <br /><sub><strong>Smart Tables</strong> — structured tables, dashboards, and 1:1 linked Forms</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/readme/office-whiteboard.webp" alt="Whiteboard canvas with project kickoff milestones and sticky notes" width="100%" />
      <br /><sub><strong>Whiteboard</strong> — freeform canvas, sticky notes, and mind maps</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/readme/office-slides.webp" alt="Slides presentation editor with slide filmstrip and speaker notes" width="100%" />
      <br /><sub><strong>Slides</strong> — slide decks, speaker notes, and presentation mode</sub>
    </td>
  </tr>
</table>

### Visual cross-app workflows (`Flows`)

Flows lets you wire workspace events, conditional branches, approval waits, incoming webhooks, external connectors, and optional agent steps on [Open Workflow DSL 1.0](docs/standards.md). Every flow runs static checks before you turn it on, so missing inputs or broken references show up in the editor instead of failing silently in production.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/flows-dark.webp" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/readme/flows-light.webp" />
    <img src="docs/assets/readme/flows-light.webp" alt="Studio visual workflow builder displaying an approval-triggered branching flowchart" width="100%" />
  </picture>
</p>

### Replaceable interface packs

Teams already have muscle memory. Open Workspace ships a Google Workspace-style layout by default alongside a standalone Slack-style pack, both with light and dark themes plus English and Simplified Chinese ([docs/ui](docs/ui)). Here is the same team space in both packs:

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/readme/pack-google-chat.webp" alt="Team chat space rendered in the default Google Workspace interface pack in light mode" width="100%" />
      <br /><sub><strong>Google pack (Light)</strong> — default suite navigation and chat view</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/readme/pack-slack-chat.webp" alt="The exact same team chat space rendered in the Slack interface pack in dark mode" width="100%" />
      <br /><sub><strong>Slack pack (Dark)</strong> — left app rail and compact channel layout</sub>
    </td>
  </tr>
</table>

---

## People and AI agents under one roof

[Connect a model](docs/guides/installation.md#connect-an-existing-model-for-ai-features) to let agents work with the conversations, files, and tasks they have permission to read.

### Review a reply in Chat

Mention your secretary in a space where the feature is enabled. The team sees your question. Only you see the draft. Choose **Send reply** to share it in the conversation, or discard it.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/readme/chat-private-review-still.webp" />
    <img src="docs/assets/readme/chat-private-review.webp" alt="Maya asks Tofu when the legacy endpoint can be retired. Tofu drafts a reply based on the Atlas discussion. Maya reviews it privately and sends it to the space." width="100%" />
  </picture>
</p>

### Follow up on unanswered email

Schedule **Find mail I need to follow up** in Flows. Your agent checks for unanswered requests, quotes the original email in your private chat, and suggests a reply. You can edit the draft and confirm the recipient before it goes out.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/readme/mail-follow-up-still.webp" />
    <img src="docs/assets/readme/mail-follow-up.webp" alt="Tofu flags Ava's request for a headcount. Maya adds the number of kits, approves the reply to Ava, and checks the sent message in Mail." width="100%" />
  </picture>
</p>

### Let your agent present slides in Meet

Choose a slide deck and let your agent walk your team through it. You can pause, resume, or take over at any time.

*🔊 Watch with sound · 36 sec*

https://github.com/user-attachments/assets/10102979-d636-4ee8-88ee-14531d6b3a52

### Unified context across your workspace

Your team’s files, messages, and meeting notes form a **private knowledge base** that stays up to date as you work.

Use the **ontology** to define your business terms and how they relate. The **knowledge graph** shows which tasks belong to each project and who owns them, with links to the original sources.

Save preferences for future conversations, like how you want weekly reports formatted. These notes stay private. You can edit or delete them anytime.

<p align="center"><img src="docs/assets/readme/unified-context.webp" width="680" alt="Search and the knowledge graph connect workspace content and linked external records to projects, agents, and workflows." /></p>

### Data security and access control

**Your organization controls where its data lives and who can access it.**

Host files, search indexes, and AI models on your own infrastructure. Manage access by user, group, or department. Agents operate within the permissions you grant.

Open Workspace supports **OpenID Connect** and **SAML 2.0** for single sign-on, **SCIM 2.0** for directory synchronization, and **OAuth 2.1** for application and agent authorization.

<p align="center"><img src="docs/assets/readme/lena-commenter.webp" width="100%" alt="The sharing dialog for Atlas Weekly Review shows Maya as Owner, Noah as Editor, and Lena as Commenter." /><br /><sub>Lena can comment on the report but can’t edit it.</sub></p>

### MCP and CLI access

HTTP, MCP, the `ows` CLI, and Flows use the same [capability catalog](docs/guides/mcp.md), permission checks, and audit log. The catalog lists the interfaces available for each operation. For example, only HTTP and the CLI support changes to approval categories.

MCP clients such as Claude Code and OpenClaw connect to `POST /workspace-api/mcp` over Streamable HTTP. In accounts mode, clients can register dynamically and request access through [OAuth 2.1 with PKCE](docs/decisions/0023-apps-sign-in-with-oauth.md). Each client acts within the permissions of the user who approved it.

Administrators manage client access in **Admin → Security → App access control**. Users can revoke a connection in **My agents**.

Use the [standalone CLI](#connect-to-an-existing-workspace) to connect to a running workspace. From a source checkout, use `pnpm ows` or `pnpm cli`. Replace the example URL with your server address and approve the device code in your browser.

```sh
pnpm ows login --server https://workspace.example.com --scope read
pnpm ows drive file list --table
pnpm ows events tail
pnpm ows --help
```

<details>
<summary><strong>More <code>ows</code> commands</strong></summary>

<br />

Host commands such as `ows service install` require `openworkspace.io`. Use `ows --help` to list commands and `ows --version` to check your version.

- **Remote workspace client:** `ows login` / `logout` / `whoami`, `ows capabilities`, `ows <module> <noun> <verb>` (mapped directly from the server catalog), `ows call <id>`, `ows files [upload|download]`, `ows sites [push|publish]`, `ows task <id> [--wait]`, `ows request wait <id>`, `ows events tail`, `ows skills [list|get]`, `ows setup`.
- **Server & host operations:** `ows start`, `ows install`, `ows service install`, `ows https init|renew|export|trust|enroll`, `ows firewall [rules|show|watch]`, `ows backup` / `backup verify` / `restore`, `ows upgrade [--check|--rollback|status]`, `ows license set`, `ows admin first <email>`, `ows account recover <email>`, `ows add mail|chat|media|recorder|speech|llm`, and cluster commands (`ows cluster enable|status`, `ows init`, `ows token create`, `ows join`, `ows status`, `ows leave`, `ows node remove`, `ows lb nginx|haproxy`).

</details>

### Build on Open Workspace

[Add a module](docs/guides/extending.md) to expose an action through HTTP, MCP, and the CLI with the same permission checks and audit log. Use the [extension SDK](apps/sdk/README.md) to add navigation and file actions, or call the API from your own app with the [TypeScript client](packages/client/README.md) (`@open-workspace/client`).

---

## What's included

| Area | What you get |
| --- | --- |
| **Drive** | My Drive, Shared Drives, Drive-style search syntax, resumable chunked uploads, file parts, file covers, sensitivity labels, retention rules and legal holds, a non-destructive image editor, and Nextcloud mounting. |
| **Office** | Docs, Smart Docs, Sheets, Slides, Smart Tables, Whiteboards, and PDFs on the [Univer Office SDK](https://github.com/dream-num/univer) with real-time editing, comments, version history, private worktrees, and Office/PDF conversion. |
| **Projects & Approvals** | [Projects](modules/projects/README.md) with milestones, Gantt schedules, linked chats and files, relationship graphs, [Approvals](modules/approvals/README.md), and progress reports or retrospectives (with or without AI). |
| **Chat** | DMs, group chats, spaces, threads, Drive-backed files, voice messages, screen capture and recording, auto-translation, space agents, and bridges for Slack, Feishu/Lark, DingTalk, WeCom, Discord, Teams, Google Chat, and webhooks. |
| **Meet** | Video calls, screen sharing, picture-in-picture, live captions, multi-track recording, speech transcription, cited AI minutes, and optional agent hosting. |
| **Phone** | Call internal extensions and make or receive business calls directly in Meet. Connect your existing PBX or SIP trunk.<br /><sub>Optional · Source build</sub> |
| **Mail** | Unified webmail with conversations, labels, and search over four backends: the native Apache-2.0 Rust mail engine (`open-workspace-mail`), Gmail, Microsoft 365, or IMAP/SMTP (plus IMAP migration). |
| **Calendar, Tasks & Contacts** | Shared calendars, availability, invitations, and coexistence with Google Calendar, Microsoft 365, and CalDAV; Tasks linked across meetings, chat, and flows; Contacts with vCard import and CardDAV. |
| **Sites & Forms** | Team sites with drafts, previews, releases, and Sheets bindings; Forms mapped 1:1 to Smart Tables with four-tier audience isolation. |
| **Flows** | Visual cross-app workflow builder on Open Workflow DSL 1.0 with pre-run checks, approval waits, webhooks, connectors, and agent steps. |
| **Knowledge & AI** | [Copilot and Workspace Agent](modules/copilot/README.md) with pending change review and prompt injection checks, full-text (`FTS5` / `tsvector`) and vector (`sqlite-vec` / `pgvector`) search, research notebooks, `schema.org` ontology, bitemporal knowledge graph, unified model routing, privacy-safe learning exports (never scoring individuals), and C2PA / GB 45438-2025 / EU AI Act marking. |
| **Admin & Platform** | Built-in accounts (passkeys & passwords), OIDC SSO, SCIM 2.0, OAuth 2.1, multi-org management, department trees, dynamic groups, audit logs, data regions, portal embedding (`embed/picker`, `embed/editor`), branding, English and Simplified Chinese, and [replaceable interface packs](docs/ui/README.md) with the Google layout by default. |

<details>
<summary><strong>Preview the Drive &amp; full app launcher</strong></summary>

<br />

<p align="center">
  <img src="docs/assets/readme/drive-apps.webp" alt="Drive file view with the full grouped Open Workspace app launcher menu open" width="100%" />
</p>

</details>

<details>
<summary><strong>Open standards supported at the boundaries</strong> (<a href="docs/standards.md">docs/standards.md</a>)</summary>

<br />

Open Workspace maintains one internal data model and exchanges open standards at its edges:

| Area | Standards |
| --- | --- |
| **Agent & API protocols** | `MCP` (`2025-03-26`), `A2A` (`1.0`), `AG-UI` (`1.0`), `OpenAPI 3.1`, `CloudEvents 1.0`, `Standard Webhooks` |
| **Evidence, ontology & provenance** | `W3C PROV-O`, `W3C Web Annotation` (`RFC 8118`, `RFC 7111`, `Media Fragments 1.0`), `schema.org` |
| **Workflows, tracing & ML datasets** | `Open Workflow DSL 1.0 (CNCF)`, `OCEL 2.0`, `XES (IEEE 1849-2023)`, `BPMN 2.0.2`, `W3C Trace Context`, `OpenTelemetry GenAI`, `Hugging Face TRL`, `OpenAI DPO`, `Croissant-RAI` |
| **Content provenance & supply chain** | `C2PA 2.1 (JUMBF)`, `GB 45438-2025 (AIGC)`, `EU AI Act Art. 50`, `CycloneDX SBOM` |
| **Identity & collaboration interop** | `OAuth 2.1`, `OIDC 1.0`, `SCIM 2.0`, `SAML 2.0 SP`, `JMAP` / `IMAP` / `SMTP`, `CalDAV` / `iCalendar`, `CardDAV` |

</details>

---

## Quick start

Open Workspace runs on **Node.js 24.7.0 or later** with SQLite and built-in Chat. No separate database or AI model is required.

The `latest` tag tracks the current beta. Use `openworkspace.io` to host a workspace or `@openworkspace.io/cli` to [connect to an existing one](#connect-to-an-existing-workspace). You can also [build from source](#build-from-source) or [use Docker Compose](#run-with-docker-compose).

### Run with npx

Start a local workspace without a global install.

```sh
npx openworkspace.io start
```

On first launch, open the link next to **Set up the workspace** in the terminal to create your organization and first administrator account. Keep this link private. Use the **Local** address to sign in afterward. It defaults to `http://localhost:3010`.

### Install with npm

For regular use, install the server, web apps, and `ows` CLI together. To [choose apps on first launch](#choose-your-apps), replace `ows start` with `ows start --interactive`.

```sh
npm install -g openworkspace.io
ows start
```

If port 3010 is in use, run `npx openworkspace.io start --port 3020` or `ows start --port 3020`.

Both `npx` and the global install use `~/.open-workspace` by default. To use a different directory or port, pass the same options each time you start the server.

```sh
ows start --data ./workspace-data --port 3020
```

### Choose your apps

The server enables all bundled apps by default. On the first run, `ows start --interactive` lets you choose a data directory and select apps by number. Press Enter on a blank line to save.

For scripted installs, choose **one** of these options. Both save the selection in the data directory.

| Command | Apps |
| --- | --- |
| `ows start --features drive,office` | Drive, Office, core modules, and required dependencies |
| `ows start --without chat,meet` | All bundled apps except Chat, Meet, and apps that depend on them |

### Explore a sample workspace

If prompted, choose **Skip AI setup for now**. Select **Open sample workspace** to explore Northstar Meridian with 20 simulated teammates. Open a spreadsheet from Chat, then find the same conversation and files in Projects. No API key required.

You can also [choose an industry example](docs/guides/trial-and-demo.md#try-northstar-meridian-before-inviting-a-team) or select **Continue with Clean Slate** to start empty.

### Connect to an existing workspace

Both packages provide `ows`. If you already installed `openworkspace.io`, skip the install command and start with `ows login`.

```sh
npm install -g @openworkspace.io/cli
ows login --server https://workspace.example.com --scope read
ows whoami
ows drive file list --table
```

Replace the URL with your server address. Open the link printed by `ows login`, enter the device code, and approve read access. To edit files, sign in again with `--scope "read write"`. Run `ows logout` to sign out.

For occasional use, run each command with `npx` instead of installing the CLI globally.

```sh
npx @openworkspace.io/cli login --server https://workspace.example.com --scope read
npx @openworkspace.io/cli whoami
```

### Build from source

Use **pnpm 12.29.0**. The first run builds the web app and starts a multi-user workspace in `.data/`. To [choose your apps](#choose-which-apps-to-install) before the first build, run `pnpm features --interactive` between `pnpm install` and `pnpm start`.

```sh
git clone https://github.com/dream-num/openworkspace.git
cd openworkspace
pnpm install --frozen-lockfile
pnpm start
```

1. If the installer offers to download the optional [meeting recording tools](docs/guides/installation.md#local-recording), press Enter to skip. You can add them later with `pnpm recorder:install`.
2. Open the **Setup link** printed in the terminal. Create your organization and first administrator account with a password or passkey. Keep this one-time link private. You can [explore a sample workspace](#explore-a-sample-workspace) during setup.
3. Open the **Local** address on this computer. It defaults to `http://localhost:3010` and uses the next free port through 3030 if needed.

---

## Installation & deployment

<p align="center">
  <img src="docs/assets/readme/illustration-selfhost.webp" alt="A single compact self-hosted machine connecting a team's laptops, phones, databases, and terminal tools" width="640" />
</p>

[Local network](#collaborate-on-your-local-network) · [App selection](#choose-which-apps-to-install) · [Docker Compose](#run-with-docker-compose) · [Startup options](#useful-startup-options) · [Storage](#database-and-storage) · [Hardware](#hardware-requirements) · [Services](#optional-services)

| Task | Server package (`openworkspace.io`) | Source checkout |
| --- | --- | --- |
| Start the server | `ows start` | `pnpm start` |
| Choose apps on first run | `ows start --interactive` | `pnpm features --interactive` before the build |
| Start with [LAN HTTPS](#collaborate-on-your-local-network) | `ows start --lan-https` after certificate setup | `pnpm start --https` |
| Set a port | `ows start --port 3020` | `pnpm start --port 3020` |
| Default data directory | `~/.open-workspace` | `.data/` |
| Run the CLI | `ows` | `pnpm ows` |

### Collaborate on your local network

Your team can edit Office files together on one server with the [free Univer license](#univer-office-sdk). No manual license upload is needed.

A passkey created on `localhost` won’t work at the LAN IP address. If it’s your only sign-in method, sign in again on `localhost` and create a password in **Settings → Signing in and security** before switching.

If the local server is running, stop it with Ctrl+C. Use the commands for your installation.

**Server package.** Initialize the certificate once with your server’s private IPv4 address. Start with `--lan-https` each time. If you use a custom data directory, pass the same `--data` path to both commands.

```sh
ows https init --ip 192.168.1.20
ows start --lan-https
```

**Source checkout.** Open Workspace detects your LAN address and prepares the certificate automatically.

```sh
pnpm start --https
```

1. **Check the Network address.** Find the HTTPS URL under **Network** in the terminal. From source, use `pnpm start --https --ip 192.168.1.20 --port 3010` to specify your own LAN IP and port.
2. **Trust the certificate on the host.** For the server package, verify the fingerprint and [trust the public root certificate](docs/guides/installation.md#https-on-a-private-ipv4-address). From source, use `pnpm start --https --trust` on first launch. The certificate authority for a source checkout lives in `.data/lan-https/` by default. For a new workspace, open the private setup link printed in the terminal to create the administrator account.
3. **Enroll each device.** In **Admin → Account → HTTPS and device trust → Private device enrollment**, create a [one-time QR code](docs/guides/installation.md#public-https-and-private-device-enrollment) for each device. Scan it, verify the root certificate’s SHA-256 fingerprint against the host terminal, then [trust the certificate](docs/guides/installation.md#https-on-a-private-ipv4-address) on that device.
4. **Invite your team.** In **Admin → Directory → Users**, email invitations or copy each person’s invite link. Use the same **Network** URL on the host and all enrolled devices. Trusted HTTPS also enables camera and microphone access in the browser.

The [LAN HTTPS listener](docs/guides/installation.md#https-on-a-private-ipv4-address) accepts private IPv4 addresses in `10.0.0.0/8`, `172.16.0.0/12`, and `192.168.0.0/16`. It requires accounts and cannot be combined with `--local`.

### Choose which apps to install

For the server package, [choose apps with `ows start`](#choose-your-apps). In a source checkout, run `pnpm features` to see the current selection. To change it, stop the server and open the interactive checklist in a terminal.

```sh
pnpm features --interactive
```

Use <kbd>↑</kbd> and <kbd>↓</kbd> to move, <kbd>Space</kbd> to toggle a feature, and <kbd>Enter</kbd> to save. Press <kbd>Esc</kbd> to cancel. Core modules and at least one interface pack stay enabled.

![English terminal showing the feature picker with Recording, Transcription, and Meeting minutes unchecked.](docs/assets/readme/features-terminal.webp)

Turning off **Recording** also turns off **Transcription** and **Meeting minutes**. Selecting a feature adds its required modules automatically.

| Command | Effect |
| --- | --- |
| `pnpm features --list` | Show enabled and disabled features and their IDs. |
| `pnpm features --only office,mail` | Keep the core, Office, Mail, and their dependencies. |
| `pnpm features --without chat,meet` | Remove Chat and Meet from the current selection, along with anything that requires them. |
| `pnpm features --all` | Restore the full selection. |

Your selection is saved in `workspace.features.json`, which Git ignores. It controls what the server loads and what the web app includes. The installed npm packages stay the same.

Run `pnpm start` for the first build. **If you already have a build**, run `pnpm start --build` to refresh the web app. Add `--https` for LAN access.

For automated builds, set `WORKSPACE_FEATURES=office,mail` in the build environment to override the saved selection. Docker builds accept the same list via `--build-arg WORKSPACE_FEATURES=office,mail`.

### Run with Docker Compose

Run these commands from the repository root in Bash or Zsh. Enter a strong, URL-safe password when prompted. Reuse it whenever you start the same database volume.

```sh
printf 'PostgreSQL password: '
read -rs POSTGRES_PASSWORD
export POSTGRES_PASSWORD
printf '\n'
docker compose up -d
docker compose ps
```

Open `http://localhost:3010`. [Compose](compose.yaml) runs the workspace and PostgreSQL with separate persistent volumes. Use `docker compose logs workspace` to troubleshoot startup. The endpoints `/workspace-api/health/live` and `/workspace-api/health/ready` work without signing in.

**The default Compose setup is for local access.** It publishes the port on the loopback interface and runs without sign-in. Before sharing it, configure [authentication](docs/guides/accounts.md) in the `workspace` service environment, set `WORKSPACE_URL` to your public HTTPS URL, and put a TLS reverse proxy in front. See the [container guide](docs/guides/installation.md#running-it-in-a-container) for build options and companion services.

### Useful startup options

Run `ows start --help` for server package options. The commands below apply to a source checkout. Run `pnpm start --help` for all flags. The source launcher reads environment variables and `.env.local` automatically. See the [configuration example](.env.example) and [accounts guide](docs/guides/accounts.md) for OpenID Connect (`WORKSPACE_AUTH=oidc`) and SCIM 2.0 provisioning.

| Command | What it does |
| --- | --- |
| `pnpm start --open` | Open the setup link or workspace in your browser. |
| `pnpm start --port 3020` | Use a fixed port. |
| `pnpm start --local` | Run as a single user without sign-in (`WORKSPACE_AUTH=local`). |
| `pnpm start --fresh` | Try first-run setup with a new data directory under `.data/fresh-*`. Use the default SQLite configuration for an isolated database. |
| `pnpm start --only office,mail` | Limit the installed server modules to the core, Office, Mail, and their dependencies for this run. This cannot enable apps omitted with `pnpm features`. |
| `pnpm start --without chat,meet` | Run all installed server modules except Chat, Meet, and anything that requires them. The saved selection stays unchanged. |
| `pnpm start --minimal` | Skip local Meet media, call voice, recording, and file covers. |
| `pnpm start --no-recorder` | Skip the recorder for this run. To skip the tools during installation and remember that choice, use `WORKSPACE_LOCAL_RECORDER=off pnpm install`. |

For development, `pnpm dev` starts Vite and the API with hot reload. It accepts `--accounts`, `--local`, `--fresh`, `--open`, `--no-covers`, and `--port`. Use `pnpm dev:web` for the frontend alone or `pnpm serve` for the API alone.

### Database and storage

- **SQLite** stores workspace data in `~/.open-workspace` with the server package and `.data/` in a source checkout. Set `WORKSPACE_DATA` to use another directory.
- **PostgreSQL 15+** is recommended above 50 seats. Set `WORKSPACE_DATABASE=postgres` and `WORKSPACE_DATABASE_URL` before starting a new workspace. For development, `pnpm postgres` starts a local database and prints the settings.
- **File storage** defaults to local disk. Use `pnpm storage:move` to [copy existing files to S3-compatible storage](docs/guides/installation.md#copying-file-bytes-to-s3).

For an existing SQLite workspace, [back up the data](docs/guides/installation.md#backing-up) and check the [migration requirements](docs/guides/installation.md#moving-from-sqlite-to-postgresql) before running `pnpm db:move`. Stop the server and workers first and use an empty target database. With the bundled SDK, a populated native Office collaboration store blocks migration.

### Hardware requirements

Use these [single-machine sizing estimates](docs/guides/performance.md) as a starting point. Size storage for files, mail, and backups. Calls, recording, and local AI models may need additional resources.

| Seats | Typically active at once | vCPU | RAM | Minimum SSD storage |
| --- | --- | --- | --- | --- |
| 1–50 | 5–10 | 4 | 8 GB | 250 GB |
| 50–150 | 15–30 | 8 | 16 GB | 1 TB |
| 150–300 | 30–60 | 8–12 | 32 GB | 2.5 TB |

### Optional services

`pnpm start` manages local Meet media, call voice, file covers, and the recorder when its tools are installed. Only a deployment administrator can enable recording across organizations. For other deployments, [run these services separately](docs/decisions/0016-heavy-work-optional-and-queued.md) and connect them by URL.

- **Meet** uses [mediasoup](services/media/README.md) for audio and video, [call voice](services/call-voice/README.md) for captions and agents, [FFmpeg](services/recorder/README.md) for multi-track capture, and [TURN](services/turn/README.md) for network relay.
- **[Phone](services/phone/README.md)** is a Rust service that connects WebRTC and SIP. Internal extensions work without a carrier.<br /><sub>Optional · Source build</sub>
- **File covers** use a [headless browser](services/covers/README.md). Run `pnpm covers` to start it separately.
- **Local AI** can use [sherpa-onnx](services/speech/README.md) for speech recognition and [node-llama-cpp](services/llm/README.md) for language models on your own hardware.
- **Mail** can use the [native Rust mail engine](services/mail/README.md) and [IMAP import](services/mail-import/README.md).
- **Search** includes full-text and vector search with SQLite or PostgreSQL. [OpenSearch](services/opensearch/README.md) can handle keyword ranking for large indexes.

---

## Development & verification

```sh
pnpm check       # Type-check client & server, package boundaries, migrations, schemas, capabilities, links, licenses, messages, tokens
pnpm test:unit   # Run server and script unit tests with Node's built-in test runner
pnpm build       # Production build + 100 KB gzip initial bundle budget check + third-party license notices
pnpm test:e2e    # End-to-end Playwright suite against the production build
pnpm verify      # Run all four checks in order
```

<details>
<summary><strong>Repository layout and extra workspace scripts</strong></summary>

<br />

Open Workspace is a modular pnpm monorepo:

- `platform/` — Shared contracts (`core`), localization (`intl`), client shell & UI (`client-core`), server host & execution pipeline (`server-core`), and dual-database SQL/migrations (`database`).
- `modules/` — Domain modules (`drive`, `office`, `meet`, `chat`, `mail`, `calendar`, `todos`, `contacts`, `projects`, `approvals`, `sites`, `forms`, `automation`, `copilot`, `knowledge`, `models`, `admin`, `identity`, `organization`, `authorization`, and supporting modules), each keeping its own contracts, server, and client packages.
- `protocols/` — `http` (OpenAPI), `mcp`, `a2a`, and `ag-ui` adapters.
- `connectors/` — Storage, Nextcloud, and external chat platform connectors.
- `apps/` — Entry points (`web`, `api`, `cli`, `server`, `sdk`).
- `interfaces/` — Replaceable UI packs (`interfaces/google` by default, plus `interfaces/slack`) and design tokens.
- `services/` — Optional companion services outside the core install.
- `embed/` & `packages/client/` — Embeddable picker/editor frames and the typed HTTP client SDK.

On phones, the account menu lets you switch to the desktop layout; see [mobile editor support](docs/design/clients.md#1-form-factors-in-the-page) for per-device controls. Interface icons come from [Material Symbols](https://fonts.google.com/icons) (Apache-2.0, regenerated via `node scripts/icons.mjs`) and [Lucide](https://lucide.dev) (ISC).

Additional scripts in [package.json](package.json): `pnpm covers`, `pnpm extensions`, `pnpm new:module`, `pnpm modules`, `pnpm postgres`, `pnpm db:move`, `pnpm storage:move`, `pnpm admin:first`, `pnpm account:recover`, `pnpm build:client`, `pnpm test:client`, `pnpm run sbom`, `pnpm bench:300`, `pnpm test:capacity`, `pnpm eval:agent-host`, `pnpm stability:baseline`, `pnpm stability:freeze`.

</details>

---

## License

Open Workspace is licensed under [Apache 2.0](LICENSE).

### Univer Office SDK

[Univer](https://github.com/dream-num/univer) provides a free license for Open Workspace on `localhost`, `127.*`, `10.*`, `172.*`, and `192.*` under its [free license for designated products](https://univer.ai/legal/free-license-designated-products/).

The license is issued and renewed automatically, with no manual setup required.

The free license supports real-time collaboration on a single server. Multiple collaboration servers require a [multi-node license](docs/guides/installation.md#configure-an-office-multi-node-license).

---

## Documentation

| Document | Covers |
| --- | --- |
| [docs/README.md](docs/README.md) | Full document index and documentation rules |
| [docs/architecture.md](docs/architecture.md) | Target architecture, current state, and module boundaries |
| [docs/roadmap.md](docs/roadmap.md) | Work packages, status, and Phase 1 / Phase 2 boundary |
| [docs/standards.md](docs/standards.md) | Aligned and exchanged open standards and mappings |
| [docs/glossary.md](docs/glossary.md) | Canonical terms for decisions, evidence, policies, and cross-system work |
| [docs/guides](docs/guides) | Installation, accounts, MCP, external automation, across-systems workflows, operations, trial & demo, extending |
| [docs/ui](docs/ui) | Default client specification, menus, covers, and WCAG 2.2 AA accessibility |
| [docs/decisions](docs/decisions) | Architecture decision records (ADRs) |
| [SECURITY.md](SECURITY.md) & [docs/guides/security-response.md](docs/guides/security-response.md) | Vulnerability disclosure, signed releases & SBOM verification, EU CRA runbook |
| [LICENSE](LICENSE) & [NOTICE](NOTICE) | Apache-2.0 license and attribution notices |
| [AGENTS.md](AGENTS.md) | Repository guide and verification workflow for contributors and agents |
