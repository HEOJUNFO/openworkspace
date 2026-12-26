# Documentation

**Open Workspace is a self-hostable system of record for decisions, built on a complete workspace** ([decision 0083](decisions/0083-positioning-system-of-record-for-decisions.md)): one place with one set of rights where people and their agents prepare, discuss, decide, carry out, and review their work, keeping the full decision context for both the organization and AI.

Every document of the project, what it answers, and the rules for keeping them. Start here.

## Which document answers what

| Question | Document | Authority |
| --- | --- | --- |
| What must the system do, and how is that checked | [requirements.md](requirements.md), its supplement on Copilot and Sites, [requirements-copilot-sites.md](requirements-copilot-sites.md), the one on languages, formats, time zones and regions, [requirements-globalization.md](requirements-globalization.md), the one on calls, Meet and meeting records, [requirements-rtc-meet.md](requirements-rtc-meet.md), the one on voice input in Copilot and Chat, [requirements-voice-input.md](requirements-voice-input.md), the one on installing, the first run and the first day, [requirements-first-run.md](requirements-first-run.md), the one on accounts of the workspace's own, [requirements-accounts.md](requirements-accounts.md), the one on Chat, [requirements-chat.md](requirements-chat.md), the one on chat platforms, forwarding and their automation, [requirements-chat-bridges.md](requirements-chat-bridges.md), the one on Mail, [requirements-mail.md](requirements-mail.md), the one on to-dos beside the calendar, [requirements-calendar-todos.md](requirements-calendar-todos.md), the one on people and mentions shared by every app, [requirements-people-and-mentions.md](requirements-people-and-mentions.md), the one on the organization's knowledge, [requirements-knowledge.md](requirements-knowledge.md), the one on each person's Workspace Agent, [requirements-workspace-agent.md](requirements-workspace-agent.md), the one on Flows, [requirements-flows.md](requirements-flows.md), the one that makes every app usable by programs and agents, [requirements-agent-friendly.md](requirements-agent-friendly.md), the one on permissions and consent for agents, [requirements-agent-permissions.md](requirements-agent-permissions.md), the one on the agent as meeting host and space manager, [requirements-agent-host.md](requirements-agent-host.md), and the one on the first enterprise release, [requirements-enterprise-release.md](requirements-enterprise-release.md) | The requirements, the owner's. Ids such as `ARC-01` and `AT-01` are quoted everywhere else |
| How to set up OWS Phone in Meet and Admin | [Setup and carrier checks](../services/phone/README.md), [requirements and acceptance](requirements-phone.md), [technical design](design/phone.md) and [delivery sequence](roadmap.md#ows-phone) | Optional native phone service. Carrier qualification is separate |
| How is the system built, and where does the code stand | [architecture.md](architecture.md) | The target and the state today. Wrong wherever it disagrees with the requirements |
| How does one part work in detail | [design/](design/) | The detail of one architecture section, target like the architecture. So far: [permissions on files and documents](design/permissions.md), [automation and the standards for agents](design/automation.md), [Copilot](design/copilot.md), [Sites](design/sites.md), [a replaceable interface](design/interface.md), [interface packs execution plan](design/interface-packs.md), [globalization](design/globalization.md), [clients: phones and native apps](design/clients.md), [several machines](design/cluster.md), [models](design/models.md), [voice input](design/voice-input.md), [the agent as a call participant, and the space agent](design/agent-host.md) |
| What is one part, and what is its plan | The `README.md` in the part's directory, all listed in [AGENTS.md](../AGENTS.md#map) | The plan of that part: what it owns, offers and depends on, and its steps |
| Which Business Plus features have implementation and browser evidence | [Business Plus matrix](parity/business-plus.md) and [its acceptance requirements](requirements-business-plus.md) | The release baseline, verified in `pnpm check` |
| What is built next, and what counts as done | [roadmap.md](roadmap.md) | Work packages and their status, and the one list of what is left to the second phase |
| What has to be in place before and during the work, who provides it, and where every part stands | [preparation.md](preparation.md) | The owner's steps, accounts and services, machines, open decisions |
| What license covers Open Workspace source code and notices | [LICENSE](../LICENSE) and [NOTICE](../NOTICE) | Apache-2.0 source license ([decision 0085](decisions/0085-apache-2-license.md)); Univer SDK packages are licensed separately ([decision 0007](decisions/0007-development-license.md)) |
| What do we use from others, and under which license | [licenses.md](licenses.md) | The inventory, by [decision 0019](decisions/0019-licenses.md); `pnpm check` refuses a license the rule does not allow |
| Which standards Open Workspace aligns with internally and exchanges at its edges | [standards.md](standards.md) | Aligned (W3C PROV-O, W3C Web Annotation, `schema.org`, IBIS, OMG DMN) and Exchanged (`CloudEvents 1.0`, `OCEL 2.0`, `XES`, `BPMN 2.0`, `TRL`, `Croissant`, `W3C Trace Context`, `OTel GenAI`, `MCP`, `A2A`, `C2PA`) standards and the three standards rules |
| What each decision, evidence, policy, and cross-system term means | [glossary.md](glossary.md) | Canonical definitions shared across documents, capabilities, and UI texts |
| Why was it done this way | [decisions/](decisions/) | One record per choice that had alternatives. A record is not edited after the fact; a new one supersedes it |
| How does a portal embed a file picker or an editor | [guides/embedding.md](guides/embedding.md) | Session grants, portal integration and saved changes |
| How do I add an app, a server module or a tool | [guides/extending.md](guides/extending.md) | How the code works today |
| How do accounts and signing in work, and how are they set up | [guides/accounts.md](guides/accounts.md) | How the code works today |
| How do I ask my agent for help in a meeting and get the result afterward | [guides/meeting-agent.md](guides/meeting-agent.md) | Microphone opt-in, model setup and private meeting records |
| How does the workspace send its own mail, and how is a domain set up for it | [guides/workspace-mail.md](guides/workspace-mail.md) | How the code works today |
| How does an organization move incoming mail to the native mail engine (`open-workspace-mail`) | [guides/mail-cutover.md](guides/mail-cutover.md) | Mail import and DNS cutover |
| How is the native mail engine verified for RFC conformance, concurrency, desktop clients and public MX interop | [guides/mail-interop-acceptance.md](guides/mail-interop-acceptance.md) | RFC conformance matrix, black-box stress harness and interoperability acceptance |
| How is a server installed, run in a container, watched and moved | [guides/installation.md](guides/installation.md) | How the code works today |
| What hardware and tuning does one machine need for up to 300 seats | [guides/performance.md](guides/performance.md) | Hardware sizing, PostgreSQL/Node tuning and measured 300-seat benchmarks (`PRF-001` to `PRF-003`) |
| How do I run a local-network trial on a private IP (with local CA trust and phone QR) | [guides/trial.md](guides/trial.md) | How the code works today |
| How do I run a four-week team trial (model + model-free) and try project approvals | [guides/trial-and-demo.md](guides/trial-and-demo.md) | Four-week trial cadence, Feature Suites defaults, Send feedback, and project approval checks |
| How does an administrator install, secure, monitor, back up, upgrade and troubleshoot one machine | [guides/administrator.md](guides/administrator.md) | How the code works today |
| How is a deployment backed up, restored, watched in its logs and metrics and upgraded | [guides/operations.md](guides/operations.md) | How the code works today |
| How are schema migrations, API compatibility gates and the v1.0 release cutover run | [guides/stability.md](guides/stability.md) | How the code works today |
| How do I report a security vulnerability, verify signed releases and SBOMs, and follow the EU CRA response runbook | [SECURITY.md](../SECURITY.md) and [guides/security-response.md](guides/security-response.md) | Coordinated vulnerability disclosure, CycloneDX SBOM & Sigstore verification, and EU CRA 24h/72h reporting runbook (`RDY-BP-002`) |
| What security controls are verified against OWASP ASVS Level 2 | [security/asvs-l2-review.md](security/asvs-l2-review.md) | Self-review control matrix (`SEC-001` to `SEC-002`), ready for outside review |
| What threats and controls cover exposing a trial deployment to the internet | [security/threat-model-internet-trial.md](security/threat-model-internet-trial.md) | Pre-trial STRIDE threat model across all six external entry points, dependency audit and remediated findings (BP64 Step S.3) |
| How does the workspace mark and disclose AI-generated content across regions | [compliance/ai-disclosure.md](compliance/ai-disclosure.md) | China 2025-09-01 Measures & GB 45438-2025, EU AI Act Art. 50, C2PA format matrix and deployer checklist (BP65 Requirement W) |
| What can a program do through MCP | [guides/mcp.md](guides/mcp.md) | How the code works today |
| How do n8n, Power Automate, Zapier and external automation tools connect | [guides/external-automation.md](guides/external-automation.md) | How the code works today |
| How do decisions and workflows work across ERP, CRM and external automation systems | [guides/across-systems.md](guides/across-systems.md) | Three driver patterns, declared handovers, `traceparent` tracing, graded outcomes, stewards and circuit breakers (extends `external-automation.md`) |
| What does the default client look like and why | [ui/](ui/README.md) (including [accessibility](ui/accessibility.md)) | Behavior of the default suite, WCAG 2.2 AA compliance and Univer canvas limits, and the measures taken from Google's products |
| How do I work in this repository | [AGENTS.md](../AGENTS.md) | Rules for people and agents. `CLAUDE.md` points to it |
| How do I review changes and pull requests | [CODE_REVIEW.md](../CODE_REVIEW.md) | Review guide for people and agents: verification, UI and database checks, priorities, and GitHub submission |
| How do I run it | [README.md](../README.md) | Set-up, commands, settings |

## Decision records

A record number identifies a decision. Its context describes the system at that time. Follow amendments and linked successors when choices change. The table below points to implementation evidence. See [publishing changes](#publishing-changes) for versioning and review.

| Implementation status | Where to check |
| --- | --- |
| Implemented | [Team Drives](../modules/drive/DESIGN.md#team-drive-roles-w15), [Chat service and batched reads](../modules/chat/DESIGN.md#live-delivery-at-scale) and [PostgreSQL authorization revisions](../platform/database/DESIGN.md#writer-admission-rt1) |
| Delivered in stages | [Drive file parts and picker adoption (OD1–OD4), mention notifications and editor support (MN1–MN4)](roadmap.md#one-drive-and-one-set-of-people) |
| Optional | [Search replicas](../modules/chat/DESIGN.md#built-in-search-replicas), [dedicated Live processes and writer routing](guides/installation.md#settings) |
| Experimental, off by default | [Grouping PostgreSQL read marks](decisions/0109-chat-scoped-writers.md#group-independent-read-marks) (`WORKSPACE_CHAT_BATCH_READS`), updated in [0112](decisions/0112-chat-reader-rules-and-write-batches.md) |
| Benchmarks only | [Native Live transport](decisions/0119-native-live-transport.md), [native PostgreSQL driver](../engines/PLAN.md#rt1-native-postgresql-transport) and [projection experiments](../platform/database/PLAN.md#rt1-writer-admission) |

[CAT-27 load acceptance](../tests/perf/chat-live.md) is tracked separately from delivery of the Chat features.

| Record | Choice |
| --- | --- |
| [0001](decisions/0001-stack.md) | TypeScript on Node, Fastify, SQL by hand behind repository interfaces, Rust only as an engine |
| [0002](decisions/0002-document-tools.md) | Programs change documents through named inputs; no client code runs on the server |
| [0003](decisions/0003-requirements-baseline.md) | The requirements govern; connectors first; `WORKSPACE_` prefix; English documentation; staged migration |
| [0004](decisions/0004-postgresql.md) | SQLite by default, PostgreSQL as a supported choice at installation |
| [0005](decisions/0005-public-releases-only.md) | Use public releases by default, with a scoped exception for published Univer Insider SDK builds |
| [0006](decisions/0006-chat-and-meet-built-here.md) | Chat and Meet are built here; what is heavy is Rust |
| [0007](decisions/0007-development-license.md) | Bundled Univer runtime license for local development and separate deployment credentials |
| [0008](decisions/0008-own-module-container.md) | Modules are put together by a small container of the host's own: typed tokens, manifests checked before start, no decorators |
| [0009](decisions/0009-globalization-baseline.md) | Globalization joins the requirements; Univer's 19 languages; format region to Univer as `region`; one resolved time zone, a meeting keeps its own |
| [0010](decisions/0010-postgresql-in-practice.md) | PostgreSQL 15 or later; its transactions take turns under one lock; tests start PostgreSQL themselves; the move copies the workspace's tables |
| [0011](decisions/0011-file-model-is-the-platforms.md) | The file model stays in `platform/core`; only Drive's own routes move to its contracts |
| [0012](decisions/0012-settings-and-secrets.md) | Secrets sealed in the database; Admin changes what the database keeps and shows the deployment's; the organization is the workspace until W4; the first administrator named by address |
| [0013](decisions/0013-clients.md) | Phones through form factors registered like Univer's mobile plugins; native apps in their own repositories on published, versioned protocols; sign-in for apps comes forward |
| [0014](decisions/0014-requirements-in-english.md) | The requirements are in English, under names without a language suffix |
| [0015](decisions/0015-calls-meetings-and-minutes.md) | Calls shared by Chat and Meet; mediasoup from npm in a media process of its own; sherpa-onnx for speech; calls in the native apps; packages R1 to R10 |
| [0016](decisions/0016-heavy-work-optional-and-queued.md) | Heavy work is optional, outside first, and queued: models, media, recording and browsers as services reached by URL; the project's own under `services/`; durable queues with visible waiting |
| [0017](decisions/0017-several-machines.md) | Several machines: one package with roles; PostgreSQL with a standby, an object store and Redis in every cluster; joining by token over npm and systemd; one company's cluster first |
| [0018](decisions/0018-models.md) | Models: one module calls every model, by use; connections, uses and policies in Admin; the Vercel AI SDK inside; three levels; private model servers and an optional local one; translation by language models and machine translation |
| [0019](decisions/0019-licenses.md) | Licenses: nothing that forbids commercial use or is only source-available, Univer apart; no copyleft in the workspace's code or images; checked in `pnpm check`, notices in the build; Valkey, SeaweedFS and an LGPL FFmpeg as defaults |
| [0020](decisions/0020-organizations.md) | Organizations: several per deployment, made by its administrators; the first keeps what the deployment had; joining by verified invitation, verified domain or an open policy; groups |
| [0021](decisions/0021-tasks-events-and-audit.md) | Tasks, the outbox, the audit log and idempotency keys in the workspace database; stores that join the caller's transaction; leases; the worker as a role of the server process; delivery as tasks |
| [0022](decisions/0022-editors-on-collaboration.md) | The editors and tools on the Univer Server SDK's collaboration service; Drive's content following the unit; templates as a unit's first content; rights checked again while a document is open; conversions as queued tasks |
| [0023](decisions/0023-apps-sign-in-with-oauth.md) | Apps and programs sign in with OAuth 2.1 only: PKCE and device codes, self-registration for public clients, organizations that trust or block apps, opaque tokens checked on every call, administration as a scope of its own |
| [0024](decisions/0024-services-per-organization.md) | Each organization turns services on and off as a setting the platform asks everywhere, modules say they are essential, the tool list is paged by name without list-change notifications, administration reaches MCP only where opened, and a task keeps the grant it came through |
| [0025](decisions/0025-voice-input.md) | One voice input for every composer, its engines uses of the models module reached through the server, the device an engine an administrator allows, speaking ends in sending when the person says so; voice messages in Chat with it |
| [0026](decisions/0026-chat-files-and-guests.md) | Every file in Chat is a Drive file, uploads included; a conversation can be granted access that follows its membership; Chat's first release admits the organization's guests, without federation |
| [0028](decisions/0028-every-app-for-programs-and-agents.md) | Every app for programs and agents: each action a capability on HTTP, MCP, the command line and flows, held by a check; each change an event; outside subscribers by CloudEvents signed with Standard Webhooks; callbacks as task events; the command line generated from the catalog; a published TypeScript client |
| [0029](decisions/0029-calendar-and-todos.md) | Calendar and to-dos in the workspace's own database first; to-dos as a module of their own, `todos`, called Tasks in the interface; a due date and a planned time as two fields of one to-do; action items from minutes confirmed by their owner or the organizer; agents take over later in three ways |
| [0030](decisions/0030-people-and-mentions.md) | People and mentions shared by every app: the organization module's directory, the client core's @ picker and person card, `MentionRef` in the core, told once through notifications; a mention grants nothing |
| [0031](decisions/0031-knowledge.md) | Knowledge: a module `knowledge` with one content index, a graph with provenance and a core ontology modules extend, in the workspace's database (FTS5 and sqlite-vec, `tsvector` and pgvector), words cut by `Intl.Segmenter`, access decided at query time |
| [0032](decisions/0032-workspace-agent.md) | The Workspace Agent in the Copilot module: one per person, named and with a face, an account of the kind `agent` bound to its person, proactive by default, three autonomy levels the organization can override, cheap when idle |
| [0033](decisions/0033-flows-and-the-agent.md) | Flows and the agent: flows stay data; the agent can be a flow's starter and a step, proposes flows and answers approvals by rule; load kept down by woken runs, rules first, work done once per organization, conversations first |
| [0034](decisions/0034-flows.md) | Flows: an app after Google Workspace Studio; a flowchart drawn from a definition, edited by insertion and verified before it runs; the workspace's own durable engine with Temporal's semantics; n8n's code not used for its license |
| [0035](decisions/0035-ways-in-for-agents.md) | MCP and CLI access from one capability catalog, with shared skills, toolsets and error guidance |
| [0036](decisions/0036-flows-in-open-workflow.md) | A flow is an Open Workflow DSL 1.0 document (the CNCF's specification, formerly Serverless Workflow): capabilities as functions of a catalog, Check if as `switch`, approvals as `listen`, the agent starter from standard tasks; jq expressions; import and export are the file |
| [0037](decisions/0037-live-channel.md) | The live channel: a WebSocket server of the platform's own; events confirmed after commit by a transaction of the outbox that waits its turn; replay from the outbox within 1,000 events, else a reset; access asked for every event |
| [0038](decisions/0038-outside-subscriptions.md) | Outside subscriptions: the host's capabilities, owned by an app's grant or an administrator; a task per delivery on the queue `events.outside`; access asked as the owner before each attempt; retries over a day and a half, then paused; public https addresses only, against server-side request forgery; callbacks as subscriptions made before their task; a cursor over what the organization keeps |
| [0039](decisions/0039-controlled-chat-search.md) | Workspace owns Chat search and its history grants, with Matrix/Tuwunel behind a private origin and a controlled SDK ingress |
| [0040](decisions/0040-team-drive-ownership.md) | Team Drive ownership follows the catalog ancestry (W15) |
| [0041](decisions/0041-agent-runtime-pi.md) | The agent runtime is pi-agent-core, behind `AgentProvider`, with every model call through the models module and capabilities as its only tools |
| [0042](decisions/0042-agent-permissions.md) | What an agent may do is set at four levels, the deployment, the organization, a group and the person, each above the next, and the strictest rule wins |
| [0043](decisions/0043-agent-faces-and-names.md) | The agents' faces are robots and creatures drawn from CC0 styles with a seed of their own; their names come from lists per language; the faces superseded by 0058 |
| [0044](decisions/0044-protected-files-in-approved-browsers.md) | Protected files open only in approved browsers, bound by DBSC or a page key verified again with WebAuthn; nothing else reaches them at first |
| [0045](decisions/0045-restore-keeps-revocations.md) | A restore starts held, invalidates every session, and applies again the revocations a journal outside the machine kept |
| [0046](decisions/0046-old-mail-brought-in-with-vandelay.md) | Old mail is brought in beside the native mail server (`open-workspace-mail`), behind a task of the mail module that owns its access, progress and checks |
| [0047](decisions/0047-authorization-reads-in-file-transactions.md) | A file move checks current permissions in the same transaction as its placement, with authorization reads limited to the participating repositories |
| [0048](decisions/0048-shared-drive-naming.md) | Drive and Admin call the organization-owned storage Shared drives, keeping existing catalog and route identifiers |
| [0049](decisions/0049-chat-page-reads-through-the-service.md) | The Chat page uses the Chat service for reads and writes. The Matrix SDK runs in the server provider (M1) |
| [0050](decisions/0050-flows-expressions-and-checks.md) | Flows shares its expression interpreter and checks capability calls before activation |
| [0051](decisions/0051-ag-ui-as-an-optional-adapter.md) | Copilot shows a run in its own events; AG-UI is an adapter beside them, and apps describe their surface in the core |
| [0052](decisions/0052-notifications-rendered-per-reader.md) | A notification is kept as a message id with typed parameters and rendered for whoever reads it; told once by a business key; two ways in, listened events and a port; push providers on Node's own HTTP and crypto, credentials as secret settings, a device bound to its app's grant |
| [0053](decisions/0053-automatic-translation-and-dedicated-services.md) | Chat translates automatically for the reader who turned it on, as Google's does: one setting at three levels, off by default; the action on one message stays, and neither shows without a translator; a service that belongs to one feature, as a machine translation service does, is configured with that feature and still called through `models` |
| [0054](decisions/0054-ai-features-are-turned-on.md) | Configuring a model turns nothing on: each AI feature is off until an administrator turns it on and confirms its model; a kind's default is a proposal; the quick set-up is a shortcut through the same list; a deployment keeps what it uses |
| [0055](decisions/0055-connections-to-outside-services.md) | Connections to outside services are personal or the organization's, with MCP servers as the general connector; administrators approve connectors by audience; a tool is a write unless it says it only reads; flows, Copilot and the agent use them, each person through their own |
| [0056](decisions/0056-service-accounts-and-consent.md) | One endpoint, two kinds of caller: a person through an app, or a service account an organization's administrators make, with only the access it is given; consent names the account and the organization; nothing reads across organizations |
| [0057](decisions/0057-first-run-led-by-the-agent.md) | The first run follows what was installed and is led by the agent: a model kept once it answered, the agent met in conversation, set-up it can help with, a first day that shows by doing; nothing on by passing a page |
| [0058](decisions/0058-the-agents-face-is-gaze-and-alive.md) | Every agent has one living face, the CC0 style Gaze drawn from its seed and moved by an MIT motion engine; a still twin where nothing can move; adjusting it is in 0060; the style and the engine superseded by 0061 |
| [0059](decisions/0059-accounts-of-the-workspaces-own.md) | The workspace keeps accounts of its own in the identity module: passkeys first, a password as the other way, invited by default, recovery without a mail server; later it signs people in for other tools |
| [0060](decisions/0060-the-agents-face-can-be-adjusted.md) | A person adjusts their agent's face within the one style: shape, color, eyes, a draw at random, a reset; no upload and no other style; what is adjusted is named anew in 0061 |
| [0061](decisions/0061-the-agents-face-is-an-open-bot-avatar.md) | An agent's face is an object with eyes, drawn and moved by the MIT package Open Bot Avatar: a set of shapes, two colors, six states and a mood, a still twin drawn on the server; DiceBear and the motion engine are not added |
| [0062](decisions/0062-phone-layouts-follow-the-design-standard.md) | On a phone the default client follows the design standard, the tokens and Material Design 3 for compact windows, held by the end-to-end tests; Google's phone page is compared only where one exists |
| [0063](decisions/0063-voice-listening-states-follow-the-design-standard.md) | The voice input's idle state is compared with Google Docs and Chat; its listening states follow the design standard and are held by tests |
| [0064](decisions/0064-load-figures-wait-for-the-second-phase.md) | Chat's load test (CAT-27) and Knowledge's ten million passages (KNO-050) are measured, missed on the reference runner, and left to the second phase with what they need |
| [0065](decisions/0065-the-second-phase-has-one-list.md) | What is left to the second phase is kept in one list in the roadmap; shared storage's run on a cloud store joins it, and N1 is done without it |
| [0067](decisions/0067-postgresql-locks-per-store.md) | PostgreSQL's transactions take turns by the stores they touch, two releases never overlap, and the outbox's readers wait behind events still being published |
| [0068](decisions/0068-chat-locks-per-organization-taken-at-start.md) | Chat's transactions take turns by organization; every lock, an organization's too, is taken when a transaction begins, in one fixed order, and a statement that reaches an organization its transaction did not name is refused |
| [0069](decisions/0069-agent-delegation-and-confirmations.md) | Agents act by grants bound to acts and resources kept by the server; an organization's agent passes two checks; confirmed acts are fingerprinted; refusals keep their codes and say the way out; "My agents" belongs to identity; agent changes to a document can require review |
| [0070](decisions/0070-outside-agents-and-tools-in-places.md) | Outside agents (over A2A) and outside tools (over MCP) are connectors in one registry, admitted by the organization and granted by each person; a mention is one task with a credential of its own; each outside chat platform is a connector behind one interface, the workspace's Chat first and Slack next |
| [0071](decisions/0071-chat-bridges.md) | Forwarding, conversation rules and sync to Slack, Teams, Google Chat, Discord and Feishu share one set of targets and one recipient picker; Me is a conversation with oneself; encrypted conversations stay inside; outside authors have no accounts; connections a platform needs open are kept by the workers |
| [0072](decisions/0072-the-agent-hosts-and-manages.md) | The host's own Workspace Agent hosts a meeting as a participant the server holds, under an appointment bound to that meeting; it hears the room once the host turns that on and everyone is shown it; in Chat a space's agent acts on its own only in managed mode; in public it uses only what everyone present may read |
| [0073](decisions/0073-business-plus-scope.md) | Phase 1 Business Plus scope: internal native mail (`open-workspace-mail`) and media services first, live acceptance required for external integrations, workspace CRM and GitHub connectors, no SAML identity provider, platform retention port before policy deletion, and 57 excluded rows |
| [0074](decisions/0074-departments.md) | Departments as a tree inside one organization with primary and secondary membership, automatic department groups, scoped department administrators, strict separation of business and IT roles, removal of W16 group administrators, and ordered IT exceptions on groups (amends 0042) |
| [0075](decisions/0075-trial-internet-stored-data-imports-data-nodes.md) | Network prerequisites, stored-data upgrade checks, file imports and Flows data connections |
| [0076](decisions/0076-roles-approvals-forms-learning-data.md) | One authorization model across apps with declared privilege catalog, prebuilt/custom admin roles, scoped assignments, `organization.role` holders with approval limits & SoD, dynamic groups, app role mapping and access review (BP57); dedicated-record approvals with file locking, hub and DoA chains on Flows (BP55); Forms bound 1:1 to smart tables with 4-audience isolation and local abuse challenge (BP56) plus incoming-webhook flow starter (BP52 Step C); organization learning datasets with structure-only default capture, TRL + Croissant-RAI exports, external training, in-workspace evaluation and ontology graph view (BP54) |
| [0077](decisions/0077-learning-data-never-evaluates-individuals.md) | Aggregate learning metrics, minimum group sizes and restrictions on individual queries |
| [0078](decisions/0078-ai-features-follow-role-models.md) | AI features follow the model of their role dynamically instead of copying a model ID (superseding point 2 of decision 0054 while keeping point 1: configuring a model turns nothing on); role fallbacks inherit, overrides stay advanced, and roles resolve per AI configuration release so department rollouts, sandbox replays and A/B experiments stay whole (BP61, BP59) |
| [0079](decisions/0079-ai-content-disclosure.md) | Regional disclosure settings, visible labels, metadata and the limits of export support |
| [0080](decisions/0080-outside-services-through-connectors.md) | Administrator-configured connectors for web search, reading and external services |
| [0081](decisions/0081-bitemporal-knowledge-access.md) | Bitemporal knowledge: every historical query (`asOf`, `knownAt`, `knowledge.fact.history`) and conflict review checks the caller's current access to underlying sources at query time (extending 0031); point-in-time historical access is explicitly refused, and personal erasure physically removes every bitemporal version (BP68) |
| [0082](decisions/0082-ai-output-feedback.md) | AI output feedback: 4-level non-interruptive explicit feedback taxonomy (Levels 0–3), extended implicit signals stored in the BP54/N.6 learning table with weights, knowledge-before-models Part U review routing, strict org-local privacy with S.1 minimum group size and cross-dataset deletion, and Decision 0054 no-model gating (BP69) |
| [0083](decisions/0083-positioning-system-of-record-for-decisions.md) | A self-hostable system of record linking decisions to their sources and outcomes |
| [0084](decisions/0084-phase-1-boundary.md) | Phase 1 covers a single-machine deployment for up to 300 people, decision workflows and release criteria |
| [0085](decisions/0085-apache-2-license.md) | Open Workspace source is licensed under [Apache-2.0](../LICENSE). See [NOTICE](../NOTICE) for separate third-party terms |
| [0086](decisions/0086-agents-decide-within-delegation.md) | Agents deciding within delegation: per-type `agentDecision` (`not allowed` default, `with review` default-on mode via BP60 pending change, bounded audited `without review` opt-in), extending AX1 delegation with Part N.5 outside-content exclusion (BP71, BP74) |
| [0087](decisions/0087-policies-in-force.md) | Policies in force: Drive documents labelled `"Policy"` whose BP55 approved/locked version is in force for `[effectiveFrom, effectiveUntil]`, `Policy` in the core ontology, compliance-only acknowledgement never evaluating individuals (0077), no separate policy module (BP71, BP84) |
| [0088](decisions/0088-time-in-decisions.md) | Time in decisions: six times and one availability constraint modelled on `modules/projects`, execution plans reusing Univer Bases Gantt smart tables and `modules/todos`, no separate project-management module in Phase 1 (BP71, BP83) |
| [0089](decisions/0089-decision-evidence-anchors-provenance-stances.md) | Decision evidence: completed 19-kind `PassageAnchor` with quotes, locations aligned to W3C Web Annotation, provenance aligned to W3C PROV-O without RDF, versioned options, stated/inferred/confirmed assertions, lineage by independent origin, non-voting stances on proposals, and no retroactive history mining in Phase 1 (BP71, BP85–BP92) |
| [0090](decisions/0090-drive-search-query.md) | Drive search: one query line read by the page, its address and `drive.file.search`; Enter opens a results page at `#/search?q=`; Drive's words found in names and inside Drive's files; content across the workspace beside the results (DS1) |
| [0091](decisions/0091-persistent-file-covers.md) | Persistent file covers in `BLOB_STORAGE`, PDF (`pdfjs-dist`) and in-memory Office original rendering, scene-based edit debounce, and bare-metal `pnpm covers` companion (DS2) |
| [0092](decisions/0092-image-editor-in-phase-1.md) | The image editor is built in Phase 1 after Google Pics, as a file of its own kind next to the upload that keeps the source and a frame over it; the video editor stays frozen. Amends 0084 |
| [0093](decisions/0093-one-drive-file-parts-and-one-picker.md) | File parts (OD1) and [migration to shared Drive pickers](roadmap.md#one-drive-and-one-set-of-people) (OD2–OD4) |
| [0094](decisions/0094-mentions-held-then-told-and-in-the-editors.md) | Delayed mention notifications and undo (MN1) and [editor integration](roadmap.md#one-drive-and-one-set-of-people) (MN2–MN4) |
| [0095](decisions/0095-protected-parts-in-the-authorization-service.md) | Protected parts of a document: the SDK keeps which part is protected, the grants live in the one authorization service as a narrowing under the file, asked per object, with people from the directory. Amends design/permissions.md, section 7 |
| [0096](decisions/0096-chat-captures-beyond-google-chat.md) | Chat's composer captures screenshots and screen recordings as extensions beyond Google Chat, through one capture source in client-core that Meet's sharing uses too and a desktop shell later replaces; nothing is converted on a server, and every capture ends in the composer and on the clipboard |
| [0097](decisions/0097-the-call-stays-in-the-tab.md) | A call stays while the person moves in the workspace: the shell holds the room above the routes and docks it, and a tab and a browser are in one call at a time |
| [0098](decisions/0098-picture-in-picture-in-the-browser.md) | Picture-in-picture is the browser's floating window, through client-core, opened from More options and by itself as Google Meet opens it; the person's choice is kept in the browser |
| [0099](decisions/0099-private-google-calendar-synchronization.md) | Separate consent for synchronizing private Google meetings |
| [0100](decisions/0100-embedded-search.md) | Embedded Tantivy search by default, with database fallback and live access checks |
| [0101](decisions/0101-chat-live-delivery.md) | Chat delivery over the shared workspace Live channel |
| [0102](decisions/0102-office-pictures-move-at-start.md) | Office's pictures stored by the Univer SDK before parts move onto parts of their documents' files at each start, where the worker runs, without rewriting content; the SDK's records stay read-only until copies made before parts have their own. Applies 0093, point 4 |
| [0103](decisions/0103-pictures-drawn-by-the-covers-service.md) | Pictures are decoded and drawn for programs on the optional covers service, with the canvas Chrome draws with, each in a process of its own within published limits; TIFF is read through a permissive library, HEIC only by a program the service's operator adds; a source's 24 MB limit goes on a workspace server |
| [0104](decisions/0104-a-model-changes-a-picture.md) | What a model makes of a picture is a new picture in the same image file, beside the one that arrived; of a change to a part only the part is kept; absent without a model and the covers service |
| [0105](decisions/0105-native-rust-mail-engine.md) | Native Rust mail service for self-hosted mail with tenant isolation, shared authorization and delivery history |
| [0106](decisions/0106-search-replicas.md) | Optional dedicated search replicas for workspace and Chat queries |
| [0107](decisions/0107-interface-packs-slack-and-organization-choice.md) | Interface packs in Phase 1: Slack pack before Microsoft 365, organization-level pack choice with personal light/dark and lockable multi-palette presets (default Blue), two-tier persistent regions, CSS `@layer`, native `<select>` with `base-select`, standalone zero-inter-pack-dep installs with O(1) lazy loading, and full `@material/web` removal (amends 0084) |
| [0108](decisions/0108-model-network-routes.md) | Model network routes and local proxy settings |
| [0109](decisions/0109-chat-scoped-writers.md) | Concurrent Chat writes and ordered cursor publication. See 0112 and 0114 for later changes |
| [0110](decisions/0110-live-pool-and-chat-admission.md) | Optional dedicated Live processes, API fallback and shared Chat sender limits |
| [0111](decisions/0111-chat-read-batches.md) | Batch concurrent reads on the primary and recheck private catch-up pages for each reader |
| [0112](decisions/0112-chat-reader-rules-and-write-batches.md) | Validate reader rules and group writes at the owning process. Grouped read marks are off by default |
| [0113](decisions/0113-shared-authorization-inputs.md) | Reuse authorization inputs across modules. 0114 replaces the digest check |
| [0114](decisions/0114-authorization-revisions.md) | Transactional PostgreSQL revisions for authorization inputs and scoped web session reads |
| [0115](decisions/0115-space-owned-agents.md) | A Chat space can own a credentialless agent with shared history and viewer access to its own file grants |
| [0116](decisions/0116-chat-thread-navigation.md) | Chat threads use existing follows and per-reader search |
| [0117](decisions/0117-decision-goals-identity-and-reports.md) | Historical project proposal. [0122](decisions/0122-projects.md) supersedes the application and identity design. |
| [0118](decisions/0118-chat-burst-admission-and-commit.md) | Bound capability bursts and prepare Live delivery during a write |
| [0119](decisions/0119-native-live-transport.md) | Benchmark native Live transport separately from authorization |
| [0120](decisions/0120-group-space-membership.md) | Optional Chat space sync with direct and group membership sources |
| [0121](decisions/0121-notification-feeds.md) | Shared notification records, optional app feeds and Chat read positions |
| [0122](decisions/0122-projects.md) | One project workspace with independent source permissions |
| [0123](decisions/0123-activity-retention.md) | Organization event retention and personal work reports |
| [0124](decisions/0124-group-mail.md) | Separate group addresses, individual mail policies and verified replies |
| [0125](decisions/0125-shared-agent-maintenance.md) | Delegate maintenance of an assistant profile without sharing credentials |
| [0126](decisions/0126-personal-models.md) | Separate interactive personal keys from enterprise model routing |
| [0127](decisions/0127-local-recorder.md) | Provision local recording tools independently of deployment permission and automatic capture |
| [0128](decisions/0128-project-approvals.md) | Use Approvals for project sign-off across the page and program channels |
| [0129](decisions/0129-meeting-replay.md) | Keep a single verified replay for new Meet captures |
| [0130](decisions/0130-meeting-notes-video.md) | Offer video as an option within AI meeting notes |
| [0131](decisions/0131-office-license-renewal.md) | Enroll and renew the free Univer license once per installation |
| [0132](decisions/0132-dedicated-office-conversions.md) | Assign queued Office conversions to one dedicated cluster member |
| [0133](decisions/0133-recommended-meeting-features.md) | Enable recommended AI features and review meeting minutes before posting |
| [0134](decisions/0134-workspace-address.md) | One workspace address for links, callbacks and background jobs |
| [0135](decisions/0135-meeting-visitors.md) | Shared links, personal invitations and call-only access for external visitors |
| [0136](decisions/0136-private-review-references.md) | Private references for document review and exclusions from learning |
| [0137](decisions/0137-native-phone-service.md) | Optional native Rust phone service for Meet calls, company extensions and SIP lines |
| [0138](decisions/0138-industry-members.md) | Industry templates create ordinary memberships with temporary sign-in |
| [0141](decisions/0141-workbench-desk.md) | Workbench becomes a desk of widgets that each app draws in up to five sizes, quiet by default and arranged by each person. A person can also say what to watch |
| [0143](decisions/0143-organization-currency.md) | The organization's own currency follows its format region until somebody sets it |
| [0144](decisions/0144-formats-follow-language.md) | Dates and numbers follow a person's interface language until somebody chooses a format region |

## Rules

1. **English.** Write documentation and examples in English ([decision 0014](decisions/0014-requirements-in-english.md)). A translation preserves the requirements. See [AGENTS.md](../AGENTS.md#rules) for code and translation catalogs.
2. **One fact, one place.** A fact is written in the document that owns it and linked from the others. The table above says who owns what. A guide does not restate the architecture; the architecture does not restate a guide's steps.
3. **Target and today are told apart.** The architecture describes the target and marks what exists under "Today". A design says in its status line what of it is built. Guides describe only what runs. Nothing describes a plan as if it were built.
4. **Requirements are quoted by id.** A section, a work package or a test that implements a requirement names it.
5. **Documents change with the code.** A change that makes a document wrong fixes the document in the same commit. A new module or app updates the guide that lists them; a structural change updates the architecture's "Today" and its coverage table.
6. **Decisions are records.** Use the [template](decision-template.md) and add one row to the [index](#decision-records). Correct errors, links and publication issues in place. When the choice changes, add a successor and link it from the original status line. Preserve the original scope when only part of a decision changes.
7. **Check references.** `pnpm check` includes the documentation checks described below.
8. **Measures come from the product measured.** A number in [ui/](ui/README.md) was read from the Google product it names. One that was not measured says so.

## Publishing changes

| Document | When to update |
| --- | --- |
| Requirements | Keep stable requirement IDs. Increment the specification version for approved changes to scope or acceptance criteria. Editorial fixes keep the same version. |
| Decisions | Use `Date: YYYY-MM-DD. Status: proposed.`, then `accepted`, `superseded` or `deprecated` as appropriate. A first-recorded date in an older record identifies its first commit. Approval and delivery are tracked separately. |
| Guides, architecture and designs | Update affected behavior, defaults and compatibility with the code. Use the product tag for a release or the commit SHA for an unreleased snapshot. Individual pages need no release numbers. |
| Module READMEs and plans | Keep current coverage and limitations in the README. Link roadmap milestones to acceptance evidence. Keep temporary branches, assignments and scheduling on the relevant issue or pull request. |
| Experiments and measurements | For an opt-in experiment, document the switch, default, limits, evidence and criteria for enabling or retiring it. Keep benchmark-only options in the test documentation with the commit, environment and date. |

### Before publishing

Keep the requirement, technical trade-off, outcome and evidence. Omit internal discussions, individual instructions, private pricing discussions, private repository references and unconfirmed vendor commitments. Describe the behavior of policy controls and preserve published license terms, attribution and known limitations.

Use synthetic examples. Exclude customer data, account identities, personal paths, credentials and license values. Review images, logs, commit messages and both sides of the diff before pushing. Use the [private reporting process](../SECURITY.md#reporting-a-vulnerability) for uncoordinated security findings.

Run `node scripts/docs.mjs --staged` on the proposed commit. `pnpm check` checks the checkout and CI compares the pull request with its base. The checker verifies local files, Markdown headings, decision numbers and index coverage. It requires dates and statuses on new decisions.

Publication checks cover added lines in Markdown, source files, tests, configuration, build scripts and CI workflows. The two generated development licenses are managed separately. Likely credentials, personal paths and packages marked done with external acceptance pending fail the check. Review prompts flag possible account identities, coordination notes, temporary branches and unconfirmed claims. Diagnostics omit the matched text.

## Where a new document goes

| It is | It goes to |
| --- | --- |
| A requirement | Not here: the requirements are changed by their owner, and the new version replaces the file |
| A structure, a contract, a boundary | A section of [architecture.md](architecture.md) |
| The detail of one section, when it would outgrow it | `design/`, linked from the section and naming the requirements it answers |
| A how-to for something that runs | `guides/` |
| A reference for the default client | `ui/` |
| A choice between alternatives | `decisions/NNNN-short-name.md` from the [decision template](decision-template.md) |
| A plan or a status | [roadmap.md](roadmap.md) |
