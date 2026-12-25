# Approvals

Unified Approvals hub, versioned approval templates, conditional and Delegation of Authority (DoA) approval chains, away delegation, Chat card and phone-link decisions, read-only smart-table reporting sync, and strict record-level read visibility.

Technical design: [DESIGN.md](DESIGN.md). Implementation plan: [PLAN.md](PLAN.md).

| | |
| --- | --- |
| Work packages | BP55 Step 2 |
| Requirements | Part B (B.2, B.3, B.3a, B.4), C.4, C.5, Part F |
| Depends on | `platform/core`, `platform/server-core`, `platform/client-core`, `platform/intl` |
| Today | Built (`server/`, `client/`, `skills/admin-approvals/`, migrations `635`–`639`, `877` and `878`). |

The `organization_head` step resolves active business heads from the directory at routing time. The requester cannot approve their own submission. When no eligible head remains, preview and submission report a blocking issue even if the template normally falls back to administrators. An explicit administrator target remains available for administrative approvals.

### Preparing and deciding a request

Small teams can publish a general request, time off, reimbursement or purchase with one manager review. **Customize** starts an unsaved draft. Quick setup exposes the fields, required flags, audience scope and reviewer. **Advanced setup** opens the full designer, including line items, conditions, multiple stages and cross-department review. Switching views keeps the same draft.

Both Drive and business requests accept formatted text, files and links to earlier requests. A future reviewer can see stage counts when the template opts in. Record access still starts when the request reaches their stage unless another read grant applies.

For **prepare** and **decide** (BP55), a requester can search, favorite and reuse templates. Unfinished requests and template changes are scoped to the current tab, account and workspace. The route simulator evaluates sample values without submitting or resolving people. The server resolves the actual route. The inbox can approve selected eligible requests after checking each displayed step. A failed decision stays visible for review.

A form that lets people choose a currency starts with the template's own if it is not US dollars, else with the organization's, which administrators set or leave to follow the format region in Admin › Account › Language and region. Where approval limits are only in another currency, it starts in that one, so that the route can be compared. If the form does not offer it, the first option is selected. A new template's amounts and a new limit for a personal agent start in it too, for programs as for people. What somebody picked, and every saved draft, template and request, keeps its currency.

File attachments use the Drive port to record a version at submission. Readers need their own file access. File decisions open the shared Drive review surface, scoped to the selected request.

Choose cover in a leave request, or open **Delegations** in the Approval Center. Leave cover starts only after final approval and within the chosen dates. One active or scheduled rule is supported per person. Choosing specific templates excludes Drive. Including pending work transfers eligible undecided assignments. Clear the rule to reclaim them.

A published Knowledge type owner can also start a business definition change here. It uses an organization administrator review with a fixed route. The Approval Center links to the request comparison and keeps these changes out of quick and batch decisions. No template setup is needed.

### Designing an approval workflow

For BP55 B.2–B.4 (**prepare**, **decide**, **review**), start from a quick template or an empty request. In Advanced setup, use a plus between two steps to insert a reviewer or a condition at that position. A branch runs the first matching path, then rejoins the main sequence. Use separate branch steps when both checks must run. Select a step to edit it. The phone view offers a return to the route. You can reorder within a path without dragging, duplicate a subtree, or undo an edit. The route toolbar keeps undo, redo, branch insertion and simulation together while inspecting steps. With focus on the route, use Ctrl/Cmd+Z to undo or Ctrl/Cmd+Shift+Z to redo. Text inputs keep native undo. Simulation shows resolved reviewers, skips, substitutions and copies without sending tasks.

Choose **Enter full screen** in the route toolbar to work with the diagram and step settings across the entire window. On phones, tap a step to edit it and use the back control to return to the route. **Exit full screen** or Escape returns to the template with the current edits and undo history intact. Escape closes an open dialog first.

Supply `samples` to `approvals.template.plan` or `approvals.template.generate` to validate and simulate the returned proposal in a single read. The simulator enforces the same requester and department scope as a standalone simulation. The `planExample` in `approvals.template.describe` shows the payload.

For assistant or program edits, use `addField` for new fields and `updateField` with an existing ID and type to change its label or required flag. Use complete department paths when names repeat. Ambiguous matches return questions and leave the original draft intact.

Use the organization picker to search by department path or head, narrow to siblings, or choose multiple departments. A parent selection covers that department alone. Each selected department needs an active head and joint review needs distinct people. A department added later enters the picker on refresh. Existing reviewer rules retain their IDs.

The assistant can propose a new route or revise an existing draft when an administrator enables **Draft approval workflows** in AI models. The goal, template name, field labels and routing rules go to the configured chat model. Check the proposal, apply it locally, simulate with representative values and review the release before confirming. An administrator can perform the same work without a model through the rule editor or structured plan edits.

### Business categories and reports

For BP55 B.2–B.4 (**prepare**, **decide**, **review**), open **Approval Center → Business categories** or **Admin → Apps → Approvals**. Both edit the same organization catalog. Ten localized categories are available initially. New templates select an active category. Drive requests can leave it blank. Submitted names and requester departments stay with the request across subsequent changes.

Grant `approvals.categories.manage` for the organization catalog. Grant `approvals.analytics.read` for organization or department aggregates. Neither gives access to individual requests. **Approval records** filters visible template and Drive records. **Analytics** groups requests by category, department, template, stage or date. A person can export aggregates to CSV and save private reports with optional weekly or monthly notifications. The default date range rolls over the last 30 calendar days.

## Owns

- Business categories and personal report definitions (`approvals_settings`), category selection and report aggregation
- The full Approval Center at `#/approvals` and its Awaiting me view in Studio at `#/flows/approvals`. Studio shows pending decisions. Creation, history, delegation and template editing live in the center. Old Studio template links forward the selected starter.
- Approval templates and immutable template versions (`approvals_templates`, `approvals_template_versions`)
- Dedicated approval request records, chain steps, decisions, comments, and Chat card bindings (`approvals_requests`, `approvals_steps`, `approvals_comments`, `approvals_chat_cards`)
- Away delegation rules and explicit AX1 agent approval delegations (`approvals_away_delegates`, `approvals_agent_delegations`)
- Strict record-level read visibility registered with `modules/authorization`
- Approval Center gathering template approvals, Drive file approvals, Flow decisions, Drive access requests, and AP3/agent confirmations

The Approval Center and Studio send the displayed `actionableStepId` as `stepId` when deciding a template or file approval. For files they also pass `fileVersionNumber` as `expectedVersion`. A stale card refreshes so the reviewer can inspect the new version or round before deciding. A file's review deadline is separate from the expiry of its phone link.

## Offers to others

- `APPROVAL_CARD_ACTIONS` (`platform/server-core/src/approvals.ts`): hydrates live approval Chat cards and validates Approve/Decline card clicks
- Declared events: `approvals.request.created`, `approvals.request.assigned`, `approvals.request.decided`, `approvals.request.returned`, `approvals.request.withdrawn`, `approvals.request.completed`, `approvals.template.published`, `approvals.category.changed`, `approvals.report.changed`
- Additional admin privileges: `approvals.categories.manage` (organization) and `approvals.analytics.read` (organization or department)
- Declared admin privilege: `approvals.templates.manage` (`departmentScopable: true`)

## Plan

| Step | Delivers | State |
| --- | --- | --- |
| BP55 Step 2 | Unified Approvals hub, versioned templates, DoA chains, 6 special cases, strict record visibility, Chat cards, phone links, Bases read-only sync, BP21/BP54 hooks, GM3 UI | done |
| BP73, BP76 | Projects starts or links the same approval request for sign-off. The request holds its status, materials and history across apps ([decision 0128](../../docs/decisions/0128-project-approvals.md)). | done |
