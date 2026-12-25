# Approvals: technical design

How `modules/approvals` is built. What it owns and where it stands is in [README.md](README.md); steps are in [PLAN.md](PLAN.md).

## Authoring and release (BP55, prepare and decide)

The authoring surface and programs use the same template, form, recursive chain and version contracts. The Studio canvas provides the interaction reference. The approval editor owns its rendering and never imports another module's client. Branch order is significant. A condition group contains typed leaves, nested all/any groups or an exclusion. A copied branch receives fresh IDs throughout. The shared department picker accepts authorized directory entries and emits IDs only after confirmation.

The `approvals.template` family supports HTTP and CLI. Administrative MCP exposure follows the organization setting and requires an administrative grant. The administrator's own agent uses the existing interactive administration policy. None of these operations grants the right to decide a request.

1. Read `describe` for targets, comparison operators, schema, edit shape and example. Use `get` for the template ID and updatedAt. For example, run `ows call approvals.template.describe '{}' --json`. MCP uses the same IDs with dots replaced by underscores.
2. `plan` applies ordered edits to a copy. `generate` sends the goal and template context to the configured structured-output model. The same edit interpreter handles both. Unresolved department names yield questions and discard the partial proposal. Neither path executes generated code or saves a template.
3. `validate` checks references, nesting, termination rules and directory assignments. `simulate` resolves form samples through the request resolver using a permitted requester, department overrides and delegates. It writes no requests, notifications or assignments. Samples are examples, not exhaustive path coverage.
4. `draft.save` requires the current expectedRevision when editing. Saving leaves published snapshots intact. Review a stored draft by ID and revision with `review`. Its reviewKey binds the editor, workspace, version, revision and current department heads. Confirm before `publish`. A stale key requires a fresh review. Pass the same idempotency key on network retries. The repository checks the revision inside the write transaction. Existing requests retain their starting version.
5. Grant checks run on each call. A department administrator may only simulate as another member within the managed scope. Report suggestions derive from the caller's filtered aggregates. They never update the workflow.

## Routing, progress and cover

A quick template creates a normal versioned definition. The request records step identifiers and its version. When a waiting step activates, the resolver checks its people against the directory and current delegation windows. A `department_heads` step needs eligible heads for every selected department and at least two distinct people. All-of review fails closed if delegation or role conflicts collapse the required seats. Concurrent decisions serialize on the active step and re-evaluate a vote against the same step when a peer has just voted.

Templates may enable `showUpcomingProgress`. The unfiltered All view can then show a waiting reviewer the current stage and counts without the title, requester, contents, links or actions. Link search excludes these summaries. The normal B.4 read check applies to every detail view.

The form schema declares the start and end date fields for optional leave cover. Submission converts inclusive calendar days in the requester's time zone and stores the plan with the request. Final approval rechecks eligibility and installs a still-relevant rule in the same transaction. A returned, declined or withdrawn request cannot install cover. Migration 877 adds nullable scope, pending transfer and leave reference metadata to existing rules. Reassignment preserves recorded votes and replaces outstanding tasks for eligible transfers. Drive resolves unscoped cover through the shared port and independently verifies file access. Votes retain the original reviewer and the person who acted.

## Currencies

An amount's currency is the answer to the question `currencyFieldId` names, else the table's own, else the template's `defaultCurrency`, else USD. The last one is for templates saved before new ones were given a currency; it must stay USD, because that is how they were shown and checked.

The organization's currency (`defaultCurrencyOf(context.localization)`, [decision 0143](../../docs/decisions/0143-organization-currency.md)) enters only where something begins (GLB-039, **prepare**). The rules are in the core, so the page and programs share them:

- **A request.** It starts in the template's own currency where the form offers it, else in the organization's, else at the first option (`startCurrency`, `currencyChoice`). USD on a template is not a choice of its author, because every template had it before. Where the caller's route ends at a sufficient limit, it starts in the first of these, or of the other options, that every role's limit can be compared with. An organization whose limits are still in dollars keeps filing in dollars, also with templates added since, until all of them are rewritten. A new limit for a personal agent starts in the same currency. Template lists tell the page the result as `requestCurrency`. `approvals.request.preview` and `approvals.request.create` answer a currency question that was left out the same way when the form offers the currency and the answers reach the question (`answersInCurrency`). An answer given empty stays empty and is refused if it is required. A resubmission is not filled in.
- **A template.** Creating one that asks for money, or the edit that adds a form's first amount, fills a missing `defaultCurrency` (`formInCurrency`). An edit that names no currency keeps the one the template and its tables had (`changedFormInCurrency`). Editing a template that had an amount and no currency leaves it in USD, and so does copying one. Starters and industry packs name no currency; they take the organization's and offer it as the first option if they do not list it.
- **A limit for an agent.** `approvals.agent.delegation.set` without `currency` keeps the currency of the limit it changes. A new limit starts in the organization's where requests choose a currency, and in the template's where they cannot, since a limit in another currency would never apply. `null` still means the template's default.
- **A role's limit.** The organization module starts a new one, typed or from an industry pack, in the organization's currency. A route that ends at a sufficient limit refuses a request it cannot compare, so a limit saved in another currency has to be rewritten by an administrator or needs `exchangeRates` on the step before requests start in the organization's.

## Shape

Template list entries include `canEdit` for the current caller. The list and mutation check use the same department scope. A template's visibility and access to approval records are separate from editing its definition. The designer and Workbench use this flag to open an editable template by id and recheck the list on entry.

For reports, `approvals.request.list` accepts an inclusive `completedFrom` and exclusive `completedBefore` in epoch milliseconds. Using either bound orders requests by final resolution. In the sent view the repository filters by requester, state and completion interval before limiting the query. One extra visible request sets `hasMore` without including its data in the response.

- **Dedicated operational store (B.4).** Approvals are stored in dedicated `approvals_*` tables (migrations `635`–`639`), never in a smart table, because Univer Bases permissions restrict editing only and do not hide records from readers.
- **Strict record-level READ visibility.** An approval request and its discussion are readable ONLY by:
  1. the submitter (`requesterId`);
  2. chain approvers **strictly from the moment the request reaches their step** (upcoming Step 2+ approvers receive `403`/`404` before their step activates);
  3. `copyTo` recipients;
  4. template administrators;
  5. auditors via the audit log (never raw operational reads by ordinary employees).
  Registered as a `ResourceResolver` (`approvals.request`, `approvals.template`) with `modules/authorization`.
- **Unified Hub (B.2).** `approvals.hub.list` aggregates template requests, Drive file approvals (`DRIVE_APPROVALS_PORT`), Flow approval steps (`APPROVAL_FLOW_PORT`), and AP3 access/confirmation requests (`REQUESTS`).
- **Localized previews.** Preview keeps the blocking error list for existing callers and adds optional `fieldErrors` keyed by field ID. Request detail includes the template slug for displaying starter labels. Match known default labels by starter and stable ID at read time. Preserve stored versions, selected values, routing operands and authored overrides on both SQLite and PostgreSQL.
- **Linked requests.** The picker reads template requests by newest creation time first, then by ascending ID. Each batch goes through the same record-level checks as the hub before matching the query against the title, requester, request ID, template or form content. Only visible results count towards a page. Links store request IDs, and the viewer loads the referenced records with their own permissions.
- **Chain engine & DoA (B.3, B.3a).** Evaluates server-computed form totals, nested condition branches with default branch, per-department overrides, all 4 stop rules (`levels`, `until_title_or_role`, `until_department_level`, `until_approval_limit` via `ORGANIZATION_ROLES`), and all 6 special cases (no self-approval, duplicate auto-pass, no-approver fallback, published SLA timeouts 24h/72h, away delegate with Calendar OOO + "on behalf of", and SoD conflict checks).
- **Secretary & AX1 guard (B.2).** `approvals.request.decide` is on the agent's never-list: any agent call is refused with `403` unless an explicit person-granted AX1 delegation exists for that specific template (within optional amount/expiry bounds). `approvals.request.summarize` and `approvals.request.remind` are available to the secretary.
- **Reporting sync, BP21, BP54 (B.4).** Optional sync to an admin-owned smart table via `BASE_REPORTING_PORT` locks synced records read-only via Univer Bases record permissions (`record.getPermission().setReadOnly()`). Honors BP21 retention/legal holds via `RETENTION_PORT` and emits de-identified trajectories to `LEARNING_CAPTURE` (BP54).

## Business categories and reporting (BP55, review)

The published template version stores a stable category key. A draft can have a different key. Submission records the resolved key and name on the request, together with the requester department. Drive resolves the same catalog through `APPROVAL_CATEGORIES` and retains its own snapshot. A request without a snapshot is unclassified. An administrator can adopt existing free-text template categories, disable unused entries or combine entries. Merge resolves future submissions to the destination and flattens previous aliases. Historical rows retain their submitted values. Reports can instead group by the original key.

Migration 878 stores the catalog and private reports in separate owner rows per workspace. A revision check prevents concurrent writes from silently replacing edits. The server filters aggregates by the requester's recorded department and the caller's current organization grants. The Drive metric projection excludes file ids, titles and people. Drill-down uses the regular hub's visibility rules. Aggregate permission has no effect on read access.

Dates filter by submission time. Overdue counts pending decisions past the current deadline. Mean completion time uses the final completion timestamp, and a returned request counts once even when it passes review later. Stage times use activation through the last decision. The worker checks due subscriptions independently of active approval steps. It reloads the recipient's membership and reporting permissions before sending, using the scheduled instant as part of the notification idempotency key.
