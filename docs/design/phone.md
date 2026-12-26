# OWS Phone in Meet and Admin

OWS Phone follows the Open Workspace beta release cycle. See the [operator guide](../../services/phone/README.md) for the supported configuration and the live carrier checklist. Verify inbound and outbound calls with the chosen carrier before deploying external lines.

Detail of [architecture section 25](../architecture.md#25-calls-meetings-and-their-records). Covers [PHONE-001 to PHONE-018](../requirements-phone.md), RTC-005, RTC-006 and RTC-063. See [decision 0137](../decisions/0137-native-phone-service.md) and the [proposed delivery sequence](../roadmap.md#ows-phone).

## One example from the dial pad to the public network

Alex has a workspace account, extension `1002` and a public number. Opening Alex's directory card shows the extension if it appears in the viewer's Calls directory. The handset calls that extension. Dialing the public number in Calls uses the company's authorized external line. Never infer which call the person meant from a contact match.

The company operates its own telephone switch, often called a PBX. OWS Phone supplies that switch, including extension routing and the ability to connect to another phone system. The browser is the employee's handset. A carrier supplies access to mobile and landline networks, a public number for incoming calls, and billing. An existing office PBX can supply that access instead if its owner has enabled it.

```text
 Employee browser in Meet  ←── workspace commands and events ──→  OWS API
          │                                                         │
          │ WebRTC audio                              private control and policy
          │                                                         │
          └────────────────────────→  OWS Phone in Rust  ←─────────────┘
                                       ├── WebRTC audio ── other employee browser
                                       └── SIP + audio ─── office PBX or carrier ── telephone
```

[WebRTC](https://www.rfc-editor.org/rfc/rfc8827) connects a browser's microphone and speaker to the Rust service. [SIP](https://www.rfc-editor.org/rfc/rfc3261) sets up, changes and ends a call on the provider side. RTP carries audio on that side, with SRTP when negotiated. Rust joins the two audio paths. The API authorizes calls and exchanges connection details. It never handles audio packets. A normal Meet room keeps its current media path.

## What main already provides

| Existing entry point | Change for PHONE-001 to PHONE-009 |
| --- | --- |
| [Meet home and Calls](../../modules/meet/client/Meet.tsx) at `#/meet` and `#/meet/calls` | Preserve `organization.member.list`, multi-member selection and `meet.call.start`. Lazy-load number lookup, keypad and phone preview on the Calls page when entitled. Preserve the meeting code field |
| [Directory cards](../../modules/meet/client/PhoneCard.tsx) | Read the existing session's extension list. On activation, prepare the number and verify the recipient, destination, caller extension and absence of a carrier line before requesting the microphone. A mismatch stops the call and refreshes the directory |
| [Kept call](../../modules/meet/client/call/kept.ts), [browser presence](../../platform/client-core/src/capture/call-presence.ts) and [decision 0097](../decisions/0097-the-call-stays-in-the-tab.md) | Reuse the `meet/call` slot, incoming surface, accessible controls, device menu and dock. Give a phone session its own typed key and controller. A meeting code or an answer URL cannot dispatch a paid call |
| [Chat calls](../../modules/chat/client/ChatCalls.tsx) and [Contacts](../../modules/contacts/client/Contacts.tsx) | Preserve Chat calls and `tel:`. Offer a registered Contacts action to open a number preview using private navigation state. Keep phone numbers out of URLs |
| [Admin page registration](../../modules/admin/client/pages.ts) and [Calls](../../modules/admin/client/calls.tsx) at `#/admin/p/rtc.settings` | Host an optional Business phone section beside existing call settings. Register it through the existing module and page composition pattern. Check Phone privileges separately from RTC diagnostics |
| [RTC provider declaration](../../modules/rtc/server/providers.ts) | Keep the built-in provider's `interoperation: []`. Advertise available phone directions and methods through Phone capabilities. A Phone entitlement never allows SIP participants into a Meet room |
| [Native Mail provider](../../modules/mail/server/providers/native.ts), [service](../../services/mail/README.md) and [launcher](../../apps/server/bin/mail.mjs) | Follow the native process, thin adapter and workspace authorization pattern of [decision 0105](../decisions/0105-native-rust-mail-engine.md). Give Phone its own process, release and failure boundary |


The Calls view merges the first 20 RTC calls, filtered to calls originating in Meet, and the latest 30 phone records in descending time order. Each row opens a preview. If an extension has changed hands or the line is unavailable, the person must select a new route. Deeper merged pagination remains a release target.

## Ownership and boundaries

| Owner | Implementation |
| --- | --- |
| [RTC service](../../modules/rtc/server/phone.ts) | The existing Calls module owns the six capabilities, service gate, organization directory, call occupancy, line revision, previews, leases, history and events. The server injects the clock, secrets, membership, repository, engine and event ports |
| [Meet](../../modules/meet/client/Phone.tsx) | The session ringer hosts a phone overlay. The [controller](../../modules/meet/client/call/phone.ts) uses the existing microphone and kept-call APIs. The number preview, voice-only buttons and dock stay inside Meet |
| [Admin](../../modules/admin/client/BusinessPhone.tsx) | The existing Calls settings page owns assignments, provider setup, independent direction controls, usage and pause |
| [Database](../../platform/database/src/schema/rtc.ts) | Migration 882 installs two tables on SQLite and PostgreSQL. The workspace database owns durable data and the secret store holds credentials |
| [Native service](../../services/phone/src/main.rs) | SIP transactions, registration refresh, dialogs, WebRTC negotiation, codec negotiation, RTP and SRTP bridging, tones and teardown |
| [Launcher](../../apps/server/bin/phone.mjs) and [supervisor](../../modules/rtc/server/phone-engine.ts) | Verify a local binary, check protocol version, supervise the child, support replacement, rollback and disabling |

The child receives a private pair of pipes and an empty environment. Each line carries JSON with a request sequence or a bounded event type. The initial handshake negotiates version 2. A failed child invalidates the active calls and registrations. The supervisor retries after five seconds and republishes line state. No interrupted call is dialed again. There is no public control listener.

## Provider profiles

Use the three-step setup to connect, assign, then check and save a line. Each line has one number and its own direction settings. Use **Add number** on an existing connection to reuse the server, credentials, registration, media and peer policy. Changing shared settings updates every number on that connection. Each number keeps its own name, region, access lists, destination prefixes and limits. The settings reader also accepts older single-number configurations. Leave the deployment's SIP listener off for local-only operation.

| Profile | Ask for or generate in Admin | Finish at the provider | Meaning of a successful connection check |
| --- | --- | --- | --- |
| [Twilio Elastic SIP Trunking](https://www.twilio.com/docs/sip-trunking) | For outgoing, paste the trunk's **Termination SIP URI** such as `<name>.pstn.twilio.com`. Choose IP access list, Credential List or both to match the trunk. Show the deployment's confirmed egress address for IP mode. Ask for SIP credentials only when required | Configure the matching termination authentication. For incoming, attach the number to the trunk and copy the generated OWS destination into **Origination URI** | Check address, transport and configured trust. No `REGISTER`. Outbound authorization and incoming delivery require separate calls |
| [Telnyx SIP Trunking](https://developers.telnyx.com/docs/voice/sip-trunking/get-started) | Prefer **Credential Connection**. Pre-fill `sip.telnyx.com` with an editable regional override. Ask for the SIP username and password. Offer **IP Connection** when the deployment has a known static address | Assign the number to the connection. Attach an **Outbound Voice Profile** for outgoing calls and review permitted destinations and limits. Supply the OWS address for IP routing | For credential-based incoming calls verify registration and renewal. For IP mode verify configured peers. Neither proves permission to dial out |
| Other SIP provider or office phone system | Ask for server/domain, connection method and the supplied account details if required. Ask whether the destination uses public numbers or a defined office range | Configure the peer, route a number or office extension to it, and allow the outgoing identity. Show the exact copyable target or source address when needed | Distinguish registration, challenge on outgoing call and fixed-peer trust. Show “Unverified” for anything the server cannot test |

**Twilio.** Termination means OWS calls out. Origination means Twilio calls OWS. If both authentication controls are configured, satisfy both. Use the account's eligible Twilio number or a verified caller ID. Send public numbers in international `+` format. Restrict incoming requests to configured, validated Twilio peers and the intended binding. See [Twilio's trunk setup and interoperability guidance](https://www.twilio.com/en-us/blog/elastic-sip-trunking-step-by-step-setup).

**Telnyx.** For a credential connection, loss of registration affects delivery of new incoming calls. Keep established calls and evaluate outgoing challenges separately. A successful authenticated `INVITE` does not establish incoming reachability. Treat FQDN routing as a distinct incoming option requiring an outgoing authentication choice. Defer FQDN, token and technical-prefix combinations until each is qualified. See [authentication methods](https://developers.telnyx.com/docs/voice/sip-trunking/authentication/credential-types), [outbound voice profiles](https://developers.telnyx.com/docs/voice/sip-trunking/configuration/outbound-voice-profiles) and [caller ID policy](https://developers.telnyx.com/docs/voice/sip-trunking/configuration/caller-id-policy).

**Other SIP.** Offer “Register with account”, “Authenticate outgoing calls” and “Trust fixed addresses”. Keep a separate authentication ID, realm, registrar, outbound proxy, port, transport, media protection, codec preference, keypad mode and number formatting under Advanced. Require an explicit inbound peer for unregistered service. The office system owns its numbering plan. Validate exact numbers or bounded ranges, reject overlaps and disallow arbitrary SIP URIs and unrestricted forwarding.

A SIP account authenticates a connection. A number identifies a route. An outgoing caller ID must be separately authorized. An employee login authorizes a person. Never fill any of these fields from another just because their strings happen to match.


### Draft, test and publish

The wizard keeps unsaved changes in the current page. Check validates a revision, destination policy, host, credentials present, assignments, conflicts and DNS without placing a call or registering. Save publishes the checked values and starts registration when required. A paused line can be prepared without starting service. Change the server, transport or username only with newly supplied credentials. Registration and last connected time for each direction are independent. Only the current revision can show a successful connection. Real test calls use the normal preview, user permissions and charge warning.

**Test and diagnostics** sends an unauthenticated SIP OPTIONS to the saved host only when requested. A response indicates signaling reachability. A timeout can mean the peer ignores OPTIONS. The panel separates this result from REGISTER and observed incoming and outgoing calls. Opening a test destination prepares a preview in Meet. The user still has to confirm the call.

Telnyx credential connections use the exact SIP username in the [first INVITE Contact](https://support.telnyx.com/en/articles/2026092301-identify-your-connection-in-the-first-sip-invite). A failed call can include a numeric SIP status and a short [Telnyx diagnostic code](https://support.telnyx.com/en/articles/4409457-telnyx-sip-response-codes). For example, D60 points to account restrictions on destinations, D38 to a missing outbound profile and D35 or D51 to the outgoing identity. Raw provider messages stay out of history. An error without a code requires checking the provider log by time.

| Symptom | Message and next action |
| --- | --- |
| Account authentication rejected | “Check the SIP username and password on this connection.” Offer Replace credentials |
| Registration expired while outgoing still works | “New incoming calls cannot reach this line.” Show renewal state and retry without dialing |
| Provider declines an outgoing destination | “Check the allowed countries and outgoing caller ID.” Link to the appropriate provider settings |
| An incoming call reached OWS without a matching destination | “Assign this number to a member.” Show only a masked number to an authorized administrator |
| Connected with one-way audio | “Check the media address and firewall.” Offer an operator diagnostic without displaying a raw signaling trace |

A failed probe must never trigger a real call.


## Calls, authorization and records

### Public capabilities

The [versioned definitions](../../modules/rtc/server/phone-capabilities.ts) follow the existing RTC catalog. Queries use read scope, changes use write scope. The parent Calls switch takes precedence.

| Capability | Behavior |
| --- | --- |
| `rtc.phone.settings` | Administrative read of redacted configuration, operator-provided ingress settings, registration and usage |
| `rtc.phone.configure` | Check or save assignments, shared connections, numbers, limits, pause and emergency termination, or probe a saved connection. Requires the administration privilege, a current revision and an organization administrator |
| `rtc.phone.status` | Return the member's current extension, visible directory, published outgoing identities and current device state. Only the owning browser refreshes the lease |
| `rtc.phone.prepare` | Resolve the destination without dialing. The interactive browser receives a single-use, 60-second confirmation bound to user, organization, device and revision. Programs receive a preview without media credentials or permission to start a call |
| `rtc.phone.control` | Start, answer, decline, hold, resume, transfer, renegotiate browser audio or end a call. Accept an audio offer only through the interactive HTTP path. A browser sends digits using its negotiated DTMF sender |
| `rtc.phone.history` | Return the participant's own recent entries, optionally before a timestamp |

The transactional event payloads for `rtc.phone.configured` and `rtc.phone.ended` contain a revision or call ID. A call between two temporary logins still produces one end event. Neither account retains a personal call record. Media and secrets stay out of those events. Status polling carries ringing, ownership and termination updates. The effective limits of background tabs and closed browsers still apply.

The phone process runs on the workspace host. For deployments with a media residency policy, the declared RTC media region must also describe that host. The RTC policy is checked on incoming and outgoing calls and during active calls. Operators must separately qualify the carrier's media path. Switching off Calls withdraws the organization's published lines at the next service sweep. History expires on schedule even after the phone executable is removed.

### Choosing the route

[Number resolution](../../modules/rtc/server/phone-routing.ts) recognizes a local extension first. For public calls, normalize international numbers with +, 00 or a bare country code before evaluating the prefix policy. A US region accepts ten-digit national numbers and a China region accepts eleven-digit mobile numbers. Otherwise it requires an eligible outbound line with an allowed destination prefix and compatible numbering scheme. The page offers the first matching line in administrator preference order. An API request with several eligible lines must specify one explicitly. Unsupported service codes and known restricted prefixes are denied. Do not rely on the built-in list as a complete country-specific numbering plan.

The [installed team](../decisions/0138-industry-members.md) initializes available numbers once, preserving earlier assignments and office routing prefixes. The phone revision records which members have already received a suggestion, so removing an extension is durable. The administrator edits one list of employees. Activation preserves the current assignment. Cleanup releases numbers for deleted members only. `rtc.phone.status` marks temporary accounts with `internalOnly` and indicates unavailable sign-in with `inactive`. Only the server sees grant times. Preparing, starting, answering, transferring and renewing check the current temporary grants for the participants. A changed or missing grant invalidates that route. Temporary participants cannot use or receive a carrier leg. A permanent participant keeps their own history. Temporary participants have no saved phone history.

### Session lifecycle

1. The browser asks for microphone permission, prepares WebRTC audio and submits one preview. The service checks the current membership, permissions, occupied endpoints, line capacity and revision before starting. A stale, repeated or wrong-device preview fails.
2. A local call rings one member. An external call waits for browser media readiness before sending an INVITE. A provider challenge stays within the original call. Incoming INVITEs require a trusted peer, one matching line, a valid recipient and permitted RTP address. A registered username in the Request-URI uses the To number to select the route. Ambiguous matches fail. Up to 32 recipients can ring together. A decline silences only that member and the first answer claims the session.
3. Each side uses the shared Meet call controls. Leaving the page ends the current session. Navigating within the workspace keeps the call in the dock. A missed heartbeat expires after 30 seconds and the ring timeout is 45 seconds. The supervisor checks deadlines and membership each second. A failed or canceled call never switches routes.

Hold stops audio forwarding on both legs while keeping the call and the original limit active. Only the device that placed the call on hold can resume it. A blind transfer reserves an available workspace extension, disconnects the transferring browser and keeps the other leg. It sends no new carrier INVITE. An unanswered transfer ends the call after the ring timeout.

### Durable data

`rtc_phone_settings` holds a compare-and-set revision per organization, the current settings and sealed secret references. `rtc_phone_history` upserts one record for each participant and call. An interrupted marker is written before dispatch and updated on termination. The hourly cleanup uses organization retention. Admin summaries count each call once using its original direction and first answer time, even when ringing or transfer produces several participant records. Raw SIP, SDP, digits and audio are excluded. Active sessions and confirmation tokens are intentionally ephemeral. Operate only one Phone API host.

## Media and network

The browser negotiates WebRTC audio with ICE and DTLS-SRTP. The service terminates each leg and rewrites RTP synchronization sources and RFC 4733 payload IDs. Both legs use a common codec. Automatic mode offers PCMU, PCMA, G.722 and Opus from the browser-supported set. If the peer chooses a different codec, only the browser leg renegotiates. Administrators may pin a codec. Carrier audio supports RTP or SDES-SRTP with TLS signaling. Ingress supports UDP and a separately configured TLS listener. Outbound signaling supports UDP, TCP and TLS. See [external lines](../../services/phone/README.md#external-lines) for trusted host and network configuration.

## Operational limits and recovery

Pausing a line prevents new use and permits established calls to finish. Removing a participant or disabling Business phone terminates affected calls. Review the administrator's active calls before stopping the service for maintenance. Restart with an approved binary or roll back to the previous one. The application retains one current settings revision. Record the last working non-secret values before changing a production connection.

## Packaging and dependency review

`ows add phone` accepts an operator-supplied executable. [Cargo.lock](../../services/phone/Cargo.lock) and the [crate inventory](../../services/phone/crates.json) cover 228 packages including local crates. The stripped macOS arm64 binary measured 8,500,912 bytes, 3,483,369 bytes gzip-compressed. No published artifact is needed for a source build. See the [license register](../licenses.md) for the async IGD adapter. No audio transcoding library or external PBX is bundled.

## Delivery and evidence

Follow the [proposed sequence](../roadmap.md#ows-phone) and [acceptance scenarios](../requirements-phone.md#4-acceptance-scenarios). Use project factories and dependency injection for repositories, clock, media peer, provider, permissions and failure injection. Exercise the real capability and browser entry points. Run the same repository, migration and recovery cases on SQLite and PostgreSQL.

1. Use a local SIP peer and a browser-to-Rust audio fixture to prove bidirectional audio, digits, caller cancellation, late answer, registration expiry, rejection, timeouts and teardown. Cover a relay-only browser, incompatible codec, audio in one direction only, media loss and service restart. Compare actual outgoing dialogs with authorized attempts.
2. Exercise the Meet and Admin journeys on desktop and mobile layouts with the feature absent, extensions only, incoming only, outgoing only, both and temporarily degraded. Test a member, nonmember, restricted administrator and the same user in different organizations. Verify catalogs, permissions, audit, lifecycle, accessible labels and no regression to meeting controls.
3. For each advertised provider mode, record the profile revision, provider region, transport, codec, direction, caller ID, ring and answer, two-way audio, keypad, release and a denied route. Use authorized test numbers and explicit charge approval. Keep live accounts out of CI. Mark simulator-only coverage separately. A working simulator cannot qualify a real trunk.
4. Run the usability scenario PHAT-12 before enabling each preset. Inspect each field that required help. Prefer deriving it, offering an explicit choice or moving it to Advanced. Keep required provider actions visible. Publish only qualified combinations and the operator recovery guide.

## Open

- Which initial countries, numbering plans and provider regions can be qualified with an authorized test line and local operating requirements? Keep public dialing disabled for unqualified destinations.
- Which deployment targets support the required media and distribution checks? Publish sizes and concurrency envelopes after the first complete browser-to-SIP build.
- Which organization retention policy and role grants apply to full-number support access? Keep routine diagnostics masked and restrict history to participants pending review.
- Complete field qualification for both carriers, incoming TLS and SRTP where required, relay-only networks, additional operating systems and load. Per-organization aggregate spend enforcement, saved draft revisions, one-click settings recovery and distributed session ownership remain future work.
