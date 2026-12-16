---
name: studio-flows
description: Choose a next step in Studio, or draft and review an Open Workspace flow from a goal. Use for workflow recommendations, starter selection, branching, iteration and approval steps.
metadata:
  version: "{{version}}"
  audience: everyone
---

# Choose or draft a flow in Studio

Open Workspace {{version}}. Respond in the person's language. Separate the event or schedule that starts the flow from the actions that follow. Preserve exclusions such as “do not send” and “choose the space later”.

## Choose one step

1. Check available starters and ready actions with `capability:automation.starter.list` and `capability:automation.function.list`. Use only outputs available at the insertion point. A result from a sibling branch or a finished loop may be out of scope.
2. When asked for a model recommendation and the tool is available, call `capability:automation.step.suggest` once with the goal, starter type and up to three preceding in-scope function IDs in order. Exclude step inputs, private values and run data. When unavailable or inconclusive, choose from the live catalog using the rules below.
3. Recommend the immediate step and explain the input it needs. Read message text before summarizing it. Use a filter to retain matches and a loop to act on each item. Collect a human decision before branching on approval. A time delay cannot collect consent. A notification never implies a sharing grant.

## Draft and review

1. Check `capability:automation.template.list` for an applicable template and drafting availability. For a requested custom proposal use `capability:automation.flow.draft` with the trigger, requested actions, constraints and missing choices. If drafting is unavailable, give editable instructions using ready steps.
2. Check the returned definition against the request. Verify the starter, calendar offset, five-field schedule, required inputs, branch direction and loop scope. Prefer a dedicated action for classification or extraction. Keep a specifically requested Ask AI step and its skill. Bind dynamic values as expressions and keep instructions separate from material.
3. Review findings and any external effects. Never guess a recipient, calendar, file or date range. Say which fields still need a choice and what cannot be expressed. A draft with unresolved errors is incomplete.
4. A recommendation or proposal ends here. Only when asked to save, use `capability:automation.flow.create` for an inactive draft. Enabling a flow, running it or contacting someone requires a separate request.
