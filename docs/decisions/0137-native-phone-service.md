# 0137 Native Rust phone service for Meet calls

Date: 2026-12-23. Status: proposed. Decision stage **discuss**. PHONE-001 to PHONE-018, RTC-005, RTC-006 and RTC-063.

## Context

People already call colleagues in Meet and Chat. Organizations also need to assign extensions, receive calls to a company number and let selected members call public numbers. [Decision 0015](0015-calls-meetings-and-minutes.md) and [RTC-005](../requirements-rtc-meet.md) leave telephone interoperation separate from the workspace call protocol. [Decision 0097](0097-the-call-stays-in-the-tab.md) gives calls a shared place in the browser. [Decision 0105](0105-native-rust-mail-engine.md) establishes how to run an optional native service with workspace-owned identity and administration.

## Decision

Build an optional Apache-2.0 Rust service, `open-workspace-phone`, and a thin Phone provider in the API. Own the call state machine, routing, permissions, provider profiles and operational lifecycle in Open Workspace. Evaluate released protocol and media libraries under [decision 0019](0019-licenses.md). Use the existing Calls page, call controls, incoming alerts, dock and Admin Calls settings. Keep meeting creation and existing workspace calls unchanged.

The browser speaks WebRTC to the service for telephone audio. Only the service handles carrier SIP sessions and credentials. Local extensions work without a carrier. Twilio Elastic SIP Trunking, Telnyx SIP Trunking and generic SIP share one engine and versioned setup profiles. The customer supplies the external service and controls its charges.

## Consequences

| Choice considered | Initial work | Continuing work and deployment |
| --- | --- | --- |
| Native Rust service with protocol libraries, selected | Build the two call legs, media bridge, registration lifecycle, policy integration and interoperability tests | Own call correctness and provider qualification. Distribute only the enabled engine and required codecs. Measure the complete binary before setting expectations |
| Fork RustPBX | Existing exchange functions could shorten an initial prototype. Integrating a fork requires reconciling configuration, identity, administration and storage with OWS | Maintain upstream merges and test the reduced feature set across upgrades. Removing a console alone gives no reliable estimate of the resulting service size |
| Browser directly connected to a SIP service | A compatible provider can shorten the first outgoing demonstration | Each browser needs compatible signaling, credential handling and reachability. Incoming routing, office systems and organization-wide policy would still require a trusted service |

The selected approach costs more initial telephony engineering and keeps the workspace in control of the user experience, privileges, records and release. It adds a media endpoint with public network and operational requirements. It confers no public numbers, carrier credit, emergency service or SIP access to meetings.

See the [requirements and acceptance scenarios](../requirements-phone.md), [design and dependency review](../design/phone.md) and [proposed delivery sequence](../roadmap.md#ows-phone). The [native phone service](../../services/phone/README.md) has local browser and SIP coverage. Live carrier calls still need qualification in both directions.
