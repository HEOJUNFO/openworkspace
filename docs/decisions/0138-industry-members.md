# 0138 Industry templates create ordinary members

Date: 2026-12-24. Status: proposed. Decision stages **prepare** and **discuss**.

## Context

[First run](../requirements-first-run.md) lets several people work through a case. ORG-BP-001 and STG-001 count active members for capacity and storage. PHONE-010 gives an administrator control over internal extensions. Creating a second employee when someone copies a login would split conversations, documents and assignments across identities.

## Decision

Install the case team once with the existing member role. Keep the installation's ordered member IDs for cleanup and initial extension assignment. After installation, the administrator edits every employee’s extension in the same list. Count active members from installation, regardless of credentials. The default seat limit is zero, meaning unlimited. Preserve explicit limits and the existing choice of a warning or a hard cap. Check a hard cap before installing any files and again when adding the team.

On installations with workspace accounts, a person administering the organization may issue a temporary password in the signed-in account dialog. The link contains only an alias. Login uses the same membership and password policy. Expiration and revocation end access without deleting the member. The team uses the existing [phone service](0137-native-phone-service.md) with one internal directory per organization. A member with temporary sign-in can call a colleague's assigned extension. Before a login is issued and after it expires, the extension remains visible and unavailable. Every connection checks the current grant of each temporary participant. Outside lines are unavailable to these participants, including on transfer.

An administrator can start the existing activation flow with the employee's own email. Completing activation binds that email to the original user ID, ends temporary sign-in and retires other activation links. Issuing a link alone leaves cleanup unchanged. Once activated, the member and their current extension survive template removal. An administrator can separately grant access to a configured carrier line.

## Consequences

An installation with 20 template employees and one owner has 21 active members. The capacity API reports no remaining-seat figure when unlimited. No schema migration is needed. Historical installations without an explicit cap now allow growth and their template members count toward storage. Teams with an explicit limit may show an overage without losing existing accounts. See the [guide](../guides/trial-and-demo.md), [capacity tests](../../apps/api/src/org-region-sites-bp38.test.ts) and [phone tests](../../modules/rtc/server/phone.test.ts).
