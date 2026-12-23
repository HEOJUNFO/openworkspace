# OWS Phone

An optional native audio service for **Meet → Calls**. It runs as a child of the workspace API. No Docker, second directory, external control port or separate administration site is needed. Use one API host for Phone. The first implementation keeps active sessions, device leases, previews and line ownership on that host. Keep the binary off other API and worker nodes.

## Extensions first

Use the version of the workspace that includes migration 882 and the Phone capabilities. For a source build, run these commands from the repository root with Rust 2024 support and the usual workspace dependencies.

```sh
cargo build --locked --release --manifest-path services/phone/Cargo.toml
node apps/server/bin/open-workspace.mjs add phone --binary services/phone/target/release/open-workspace-phone
```

For a packaged installation use `ows add phone --binary FILE --sha256 HASH` with an operator-approved local build. Use the same `--data DIRECTORY` on install and start. The launcher checks protocol version 2 and remembers the previous release. Restart the API after installation, `ows add phone --rollback` or `ows add phone --disable`. These commands leave assignments and history in the workspace database. An explicit `WORKSPACE_PHONE_BINARY` path takes precedence, including when running `pnpm serve` from source. No phone executable is downloaded on ordinary installation.

1. Open **Admin → Apps → Calls → Business phone** as the organization administrator. Turn it on, select two active members, check their extensions and save.
2. In a second browser profile, sign in as the second person and keep a workspace tab open. From the first, open **Meet → Calls** and select the extension. The member checkbox still starts a workspace call. Click **Call** and allow the microphone.
3. Accept on the second profile. Verify speech both ways, mute, navigate to Drive, return from the dock, hang up and check recent calls. Use HTTPS outside localhost. Browser permissions, audio autoplay, the host's UDP reachability and the existing Calls STUN/TURN settings affect media. No provider or SIP listener is required for this step.

## External lines

Only enable a line in a network approved for telephone traffic. Use a real routable address or correctly mapped NAT and keep the SIP port unchanged across NAT. The API only accepts operator-approved hosts and networks. Supply the following environment variables to the API and restart before using the wizard.

| Setting | Deployment value |
| --- | --- |
| `WORKSPACE_PHONE_SIP_BIND` | UDP listen address and port, such as `192.0.2.10:5060` on a host with that address. Leave unset for extensions only |
| `WORKSPACE_PHONE_TLS_BIND` | Optional TLS listen address, for example `192.0.2.10:5061`. Set alongside the SIP bind for inbound TLS |
| `WORKSPACE_PHONE_TLS_CERT` | PEM certificate chain file for the TLS listener |
| `WORKSPACE_PHONE_TLS_KEY` | Private PEM key file readable only by the service operator and API process |
| `WORKSPACE_PHONE_TLS_CA` | Optional PEM trust bundle for outbound TLS. Replaces the default Node root certificates for a private PBX |
| `WORKSPACE_PHONE_PUBLIC_IP` | IP address that peers can reach, advertised for SIP and media |
| `WORKSPACE_PHONE_HOSTS` | Comma-separated allowed termination or registration hosts including any explicit ports. Use exact values such as `example.pstn.twilio.com,sip.telnyx.com,pbx.example.org:5060` |
| `WORKSPACE_PHONE_SOURCES` | Comma-separated trusted incoming signaling CIDRs supplied by the operator. Select only that line's networks in Admin |
| `WORKSPACE_PHONE_MEDIA` | Approved provider or PBX RTP networks in CIDR notation. Include all provider media regions the account actually uses |
| `WORKSPACE_PHONE_PORTS` | Optional local media port range such as `20000-20199`. Allow the matching UDP traffic for browsers and telephony peers |

The examples are documentation addresses. Use the provider's current ranges and a firewall. Confirm that the carrier accepts the selected transport and audio policy. The browser side uses WebRTC with DTLS-SRTP. Automatic negotiation matches PCMU, PCMA, G.722 or Opus, with RFC 4733 digits where negotiated. Choose TLS and enable encrypted media for SDES-SRTP trunks. TLS alone protects signaling. Incoming calls require the UDP or TLS listener with the appropriate source networks. Use a local emergency calling method. Qualify regional restrictions and set carrier-side spending and destination limits before giving users access.

| Choice | What to fill in | What to configure with the provider |
| --- | --- | --- |
| [Twilio](https://www.twilio.com/docs/sip-trunking) | Elastic SIP Trunking termination host, authorized E.164 number, IP ACL and/or SIP credentials | Match the termination ACL and credential list. Assign the number to the trunk and configure origination to the reachable OWS SIP address. No REGISTER |
| [Telnyx](https://developers.telnyx.com/docs/voice/sip-trunking/get-started) | SIP connection credentials or IP connection, SIP domain and number | Associate the number for incoming calls. Attach an Outbound Voice Profile for outgoing calls. Incoming registration may replace the current device registration |
| Generic SIP or office PBX | Approved host, port, authentication method and number. Use office mode for private digits | Configure the peer's route, inbound number and a common audio codec. Keep private prefixes distinct from local extensions |

Choose **Add number** on a connection to share its credentials, transport and registration. Set the recipient or simultaneous ringing group and outgoing access separately for each number. On registered accounts with multiple numbers, the provider must deliver the called number in the request URI or To header. Start with one test member, one allowed destination prefix, a short duration limit and one concurrent call. Leave outgoing access off for incoming-only service. **Check** validates the configuration and resolves the host without placing a call. The wizard keeps edits locally until **Save line**. Saving a live inbound registration starts REGISTER. The administrator can save a line paused. A password is write-only and must be supplied again on host, transport or username changes.

After saving, open **Test and diagnostics**. A SIP OPTIONS probe checks whether the host responds without placing a call. Some servers ignore OPTIONS. Opening a test number previews its normalized destination, caller ID and line in Meet. Check the selected region for national numbers. Only the final call button dials. For failures, compare the time and any SIP or provider code with the provider log. A successful registration alone cannot confirm outgoing permission.

## Carrier acceptance checklist

Use a consenting test recipient and authorized caller ID. Test each provider connection separately. The local fixture never calls the public network.

1. Confirm that the assigned caller sees the expected number, line and charge warning. Have an unassigned member try to preview the destination. Verify denial and no carrier call.
2. Click **Call** once. Verify the displayed caller ID on the far end, speech in both directions, a menu digit where supported and teardown from each end. Hold and resume, then transfer to another workspace extension. The transferring member leaves immediately and the original line stays in use until hang-up. Check the provider call record for one call. A SIP authentication challenge can result in two INVITE messages for that one call.
3. Call the assigned DID from a separate telephone. Check the correct recipient, answer and decline, speech and remote hang-up. Verify that an unassigned DID never rings a different organization.
4. Refresh line status in Admin. Registration, incoming answers and outgoing answers are separate observations. The last connection time only applies to the current revision. Usage counts retained attempts and connected time over at most 30 days. Billing and quality require separate confirmation.
5. Pause the line and verify new calls stop while an established call can finish. Resume and retest. Disabling Business phone ends existing calls. Removing a line leaves the carrier subscription unchanged.

## Development and qualification

```sh
cargo test --locked --workspace --manifest-path services/phone/Cargo.toml
node scripts/engine-licenses.mjs --workspace services/phone --check
node --test --test-concurrency=1 modules/rtc/server/phone.test.ts platform/database/src/rtc-phone.test.ts
pnpm build
pnpm exec playwright test -c playwright.phone.config.ts
```

Build the release binary first. The Playwright configuration uses an isolated accounts installation, one browser worker with synthetic microphones and loopback ports 16573 through 16577. Use `PLAYWRIGHT_CHANNEL=chrome` for installed Chrome. Set `OWS_PHONE_SCREENSHOTS` to a directory outside the repository for optional screenshots. The test checks decoded audio energy on both browser connections and the local SIP echo, registration and call challenges, routing, caller confirmation, digits and cleanup. Provider presets are exercised with injected dependencies. No provider credentials are used.

See the [requirements](../../docs/requirements-phone.md), [design and remaining qualification](../../docs/design/phone.md), [license inventory](crates.json) and [platform license rules](../../docs/licenses.md).
