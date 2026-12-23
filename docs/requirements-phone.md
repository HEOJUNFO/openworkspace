# Open Workspace supplementary requirements for OWS Phone

Acceptance criteria for OWS Phone, 2026-12-23. Decision stage **discuss**, with a record of the call for **review**.

For: product, Meet, Admin, identity, operations and testing

[Technical design](design/phone.md) · [Decision 0137](decisions/0137-native-phone-service.md) · [Delivery sequence](design/phone.md#delivery-and-evidence)

A member opens **Meet → Calls**, types a name, extension or phone number, sees how the call will be placed and presses **Call**. An administrator assigns people and connects a company line once. Employees use their existing workspace accounts. The organization can start with extensions alone.

The [native phone service](../services/phone/README.md) adds the separate telephone interoperation allowed by [RTC-005 and RTC-006](requirements-rtc-meet.md). It leaves the existing meeting, Chat and member-call requirements intact. The controls and examples below describe the target.

## 1. What people see

**PHONE-001 Keep the familiar places.** Keep the Meet home, New meeting, Join with a code, meeting links and Calendar invitations as they are. Keep member calls in Chat. Extend the existing Calls page and its recent calls. OWS Phone is the service name. There is no additional employee app, sign-in, Phone inbox or provider picker.

| What the person chooses | What they see before starting | What happens |
| --- | --- | --- |
| Create or join a meeting | The usual meeting lobby | Meet opens a room with its existing tools and permissions |
| Alex, a member, in Calls or Chat | Alex · Workspace call | The existing member call rings Alex in the workspace |
| Assigned extension `1002` | Alex · Extension 1002 | The company phone directory routes an audio call to Alex |
| A number on an existing office phone system | Extension 204 · Office | The administrator's explicit office route applies, with a charge warning if it can dial out |
| A public number saved for Alex or typed in Calls | Phone call · +1 202 555 0142 · From Main line · Charges may apply | The approved company line calls that number |

**PHONE-002 Make the route obvious.** Offer one search field and a keypad that opens on demand. Search authorized members and assigned extensions. Offer numbers only where the person already has permission to see them. A member result defaults to Workspace call. Label each additional destination separately. Require a choice on ambiguous matches. A missed call, unavailable route, blocked destination or failed connection never switches the route or opens an external dialer by itself.

**PHONE-003 Keep dialing short and deliberate.** Show the resolved destination and outgoing identity on the call button or immediately beside it. With one authorized line there is no selector. With several, preselect the assigned default and allow a change only among permitted identities. A valid preview and one deliberate Call action suffice. Pasting, following a link, selecting a contact and opening a keypad do not place a call. In Contacts, keep the system phone link and offer a separate **Call in Meet** action that fills the preview when available.

The following example shows the current Calls page after a number is entered. The person stays on this page. The line name is plain text when there is only one choice.

```text
Meet    Meetings    Calls

[ +1 202 555 0142                         ]  [Keypad]
Phone call · From Main line · Charges may apply
                                             [Call +1 202 555 0142]

Recent calls
Alex                  Workspace call          Yesterday
Extension 1002        Missed                  Monday
```

Keep multiple selection for a workspace call. A phone call has one destination. Once members are selected, explain how to clear them before dialing a number. Never silently add a public number to a group call.

**PHONE-004 Use the same call surface.** Phone calls are audio only. Reuse Meet's incoming alert, microphone permission and device controls, connecting and ringing feedback, elapsed time, mute, end, dock and return. Add an in-call keypad for automated menus, two-way audio hold and blind transfer to another workspace extension. Hide irrelevant meeting actions including camera, presentation, invite link, notes and recording. Ask for the microphone on Call or Answer. On failure offer a useful fix before a paid call can start.

**PHONE-005 Keep one active call.** Follow [RTC-063](requirements-rtc-meet.md) across navigation and tabs. Opening a document keeps the call docked. If busy, show **Return to call** and an explicit way to end it. Never interrupt a meeting, bridge an incoming caller into it or join twice. For a busy recipient, return busy and record the attempt. Show no private caller details over a shared presentation. A reload or lost connection must never redial a number. Explain when a phone call has ended.

**PHONE-006 Answer from the workspace.** Ring a signed-in, reachable recipient with the workspace open. Show the called line, available caller number or “Unknown caller”, and Answer and Decline. A contact match helps recognition and conveys no verified membership. A number can ring several members. The first answer stops ringing for everyone. Declining silences only that member. The first release promises no wake-up of a closed browser. Unanswered and offline calls appear in recent calls when the person returns.

**PHONE-007 Keep one history.** Interleave authorized workspace and phone entries by time. Show route, direction, person or number, line, time, result and connected duration. Distinguish missed, declined, busy, canceled, blocked, answered elsewhere and failed where known. Redial reopens the same kind of preview under current permissions. If a line or extension changed hands, show the change and require fresh selection. No meeting, chat thread, transcript or recording is created by a phone call.

**PHONE-008 Keep the interface quiet.** When unavailable, preserve today's member calls, contact links and meeting screens. Hide phone actions from people without access. When an assigned service fails, keep their history and explain the unavailable route. Make keypad, alerts, device choice and call controls usable by keyboard, screen reader and touch. Use existing English and Simplified Chinese catalogs, locale formatting and time zones. Speak a legible number while preserving the exact digits to be dialed.

## 2. What the administrator does

**PHONE-009 One place to manage company calls.** Add **Business phone** in **Admin → Apps → Calls**. The deployment operator makes the optional service available. The organization administrator can then turn on extensions or connect a line. Show a precise installation or connectivity action to the responsible role when blocked. Keep all changes scoped to the selected organization. Provide no separate PBX console or employee SIP password setup.

The existing organization-wide Calls switch takes precedence. Turning off Business phone alone leaves Workspace calls enabled. An administrator who only needs colleagues to call each other by name can leave Business phone off.

**PHONE-010 Start without a carrier.** The administrator selects members, reviews available extensions suggested by the system, resolves existing assignments and saves. Support manual changes, uniqueness within the organization, reserved ranges and removal. Preview effects before bulk changes. Local extensions require no rented number or carrier account and incur no carrier minutes. Hosting still uses the operator's resources. Existing workspace calls need no extension.

**PHONE-011 Connect a line with a short guided setup.** Allow **Twilio**, **Telnyx** and **Other SIP provider or office phone system**. Explain that a SIP trunk is the connection to a provider or the company's existing phone system. A public number, calling permissions, balance and charges stay with the provider. Presets supply instructions, validation and defaults. The organization brings its own service. No bundled credit, automatic number purchase, provider management token or balance import is required.

| Step | The administrator decides | The workspace takes care of |
| --- | --- | --- |
| Connect | Choose the provider and the required connection method. Enter only the values marked in the [provider guide](design/phone.md#provider-profiles) | Offer the provider's terminology, sensible defaults and copyable values for its portal. Put protocol overrides in Advanced |
| Assign | Choose Incoming, Outgoing or both. Pick the destination member for a number and who can call out with it | Suggest a sole eligible recipient and default line. Keep outgoing access off until confirmed. Show who will ring and which number recipients will see |
| Check and enable | Review the summary, follow any provider-side steps, place or receive an approved test call and enable each ready direction | Save a private draft, run free configuration checks, show independent results and preserve the previous working version on failure |

**PHONE-012 Separate connection, number and permissions.** A connection can carry several numbers. A number can ring one member or a group and serve as the outgoing identity of several authorized people. Receiving calls grants no permission to place them. The administrator can set an outgoing default, destination regions and company limits, restrict calls to local extensions, or pause a line. Never grant the whole organization paid access just because the connection works.

**PHONE-013 Explain readiness honestly.** For each enabled direction show what was verified, when, and the next action. For example, “Outgoing test passed. Incoming needs a number assigned in Telnyx.” A connection check never places a chargeable call. A real test shows the exact destination, line and possible charge, requires explicit approval, and observes the same restrictions as a normal call. Support an incoming-only line. An outgoing success cannot certify incoming routing or two-way audio.

After setup, lead with the people and numbers affected. Keep technical settings behind the line details.

```text
Business phone                                           [Add line]
Extensions        12 members                             [Manage]

Main line         +1 202 555 0142                        [Details]
Incoming          Assign this number in Telnyx           [Show steps]
Outgoing          Tested today · Sales team              [Manage access]
```

**PHONE-014 Make changes reversible.** Allow replacing credentials without revealing stored values, checking a draft before publishing, pausing new calls, draining active calls, emergency termination by an authorized administrator and returning to a valid previous configuration. Explain which calls are affected. Disabling a member removes ringing, dialing and existing access immediately. Reassignment never transfers prior history. Removing a workspace connection does not cancel the carrier subscription.

## 3. Safety, privacy and scope

**PHONE-015 Control paid calls.** Check identity, current organization membership, line and destination rights, number format, allowed caller ID, account limits and service health before calling. Deny unconfigured routes, unsupported short codes, premium and emergency destinations by default. Require explicit destination policy before external dialing. Show that this release is unsuitable for emergency calls and direct people to their local emergency calling method. A deployment must qualify its regional rules before enabling public calling. Show usage in calls and minutes. Leave prices and the final bill to the carrier.

**PHONE-016 Protect the person and the line.** Keep carrier secrets on the server. A program can prepare an authorized preview. Placing or answering a live call requires the person at the call surface. A repeated click, reconnect, script, repeated event or transport retry cannot produce another paid call. An unknown inbound number, untrusted source or missing recipient never falls through to another tenant, a default paid route or an external forwarding number.

**PHONE-017 Limit records.** Participants see their own calls. Restrict organization diagnostics and policy changes to designated administrators, with access and changes audited. Mask numbers in routine diagnostics. Apply organization retention and deletion rules to identifiable history and operational records. Do not store audio, keypad digits, raw signaling or private contact names in operational logs. A caller gains no access to directory data, meetings or workspace documents.

**PHONE-018 Ship independently.** Offer an optional native Rust service managed with the workspace like [OWS Mail](decisions/0105-native-rust-mail-engine.md). An ordinary installation pays no Phone download, process, open port or initial client bundle cost. Failure or removal of Phone leaves member calls, meetings, Chat and Mail usable.

### First release boundary

Include browser-to-browser extensions, configured office extensions, public calls in both directions, the three setup choices, an in-call keypad, personal history and basic administration. Start with a single Phone host and direct routing to a member. Qualify each provider and connection method separately.

Defer registration of desk phones and third-party softphones, mobile wake-up, call waiting, consulted transfers, external transfers, queues, voicemail, company voice menus, recording, transcription, meeting dial-in, automatic provisioning, autonomous calling and multi-host failover. None is required to call an existing office extension through a supported SIP connection.

## 4. Acceptance scenarios

| Id | Requirements | Evidence through the real entry points |
| --- | --- | --- |
| PHAT-01 | PHONE-001, PHONE-008, PHONE-009, PHONE-018 | With Phone absent or disabled, compare enabled features, initial assets, processes and listeners. Complete a Chat call and a meeting. Repeat with the Phone service down. Then turn off Calls and verify that no Phone entry point can bypass it |
| PHAT-02 | PHONE-009, PHONE-010, PHONE-012 | Enable two members without a carrier, assign extensions, resolve a duplicate and talk both ways. Repeat the same extension in another organization with no crossover |
| PHAT-03 | PHONE-001, PHONE-002, PHONE-003, PHONE-015 | Choose the member, extension and public number for one contact. Verify distinct routes, no phone call on paste, no mixed group dialing, no paid fallback on failure and the preserved system dialer |
| PHAT-04 | PHONE-004, PHONE-005, PHONE-008 | Test permission denial, a device change, mute, keypad, docking and return, an incoming call during a meeting, another tab and reload. Repeat keyboard and touch paths in both languages |
| PHAT-05 | PHONE-005, PHONE-006, PHONE-007 | Race two answers and a remote hang-up. Check one winner, no duplicate missed entry, offline history, chronological pagination and redial after reassignment |
| PHAT-06 | PHONE-011, PHONE-012, PHONE-013 | Configure Twilio with the supported authentication options. Prove incoming and outgoing independently, validate caller ID, two-way audio and keypad. An invalid incoming target leaves the outgoing result intact |
| PHAT-07 | PHONE-011, PHONE-012, PHONE-013 | Configure Telnyx. Expire registration, distinguish lost incoming reachability from outbound authorization, renew, and repeat with outgoing denied by the provider profile |
| PHAT-08 | PHONE-002, PHONE-011, PHONE-013 | Connect an office system and a generic trunk. Verify the declared authentication modes, office numbering, public numbering and useful errors for unsupported media or ambiguous routes |
| PHAT-09 | PHONE-012, PHONE-013, PHONE-015, PHONE-016 | Prove that free checks generate no billable attempt. Deny disallowed destinations, identities, service codes and excess simultaneous usage. Race repeated confirmations and provider responses. Count actual outgoing attempts |
| PHAT-10 | PHONE-006, PHONE-014, PHONE-016, PHONE-017 | Test untrusted inbound calls, unknown numbers, same-number conflicts, membership loss, history isolation, secret rotation, masked logs, audited access and retention expiry |
| PHAT-11 | PHONE-013, PHONE-014, PHONE-018 | Upgrade, reject a broken draft, restore a working revision, drain, terminate and restart during calls. Check final records, released resources, no redial and continued Meet availability |
| PHAT-12 | PHONE-001, PHONE-003, PHONE-009, PHONE-011, PHONE-013 | Observe a member calling a colleague and a public number and an administrator connecting an existing account without coaching. Record wrong routes, unnecessary fields, dead ends and help requests. Fix any accidental charge or misleading ready state before release |
