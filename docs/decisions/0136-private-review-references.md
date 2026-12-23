# 0136 Private references for document review

Date: 2026-12-23. Status: proposed. Decision stage **review**. PND-BP-006, AGP-052 and BP60.

## Context

A reviewer may discard a proposed payment term because of a single agreement with a customer.
The action alone says nothing about the next contract. Asking why on every discard adds work,
and copying the agreement into a personal preference can outlive the reader's access to it.
The audit requirement and the controls in [decision 0077](0077-learning-data-never-evaluates-individuals.md) still apply.

## Decision

Keep the audit label. Skip learning capture for discarded Office drafts and for confirmations
the reviewer excludes. A run that produces a worktree has not yet earned a positive example.
Do not capture its tool trajectory at run completion.

In review details, let the person link two existing project bindings, the document and a
communication excerpt or approval request. Store identifiers under the workspace and owner.
Use the existing agent memory policy. Provide the pair to Copilot only in a private question
about one active project when both sources pass the usual access, filter and evidence limits.
Check the pair again before returning an answer or displaying history. Keep answers that use
these links out of learning capture and omit their text from the feedback record.

Use the authorized ontology description for vocabulary within the project evidence boundary.
Opening graph search here would let unrelated records enter the answer. Require the model to
identify the source passages behind its judgment. Resolve those passages and check compatible
inputs locally before returning any text. A model's draft and proposed inputs confer no permissions.
The existing time reader and decimal ledger handle bounded date and quantity checks.
For an action, keep the proposed prerequisites distinct from observed results. Compare them within
one selected project, giving a matching task or approval its recorded status. A checked alternative
can satisfy an explicit choice. If evidence conflicts, use at most the same single authorized retry.
The model still interprets the text and selects the conditions. These checks grant no authority to
act, change a mapping or transfer a rule to another project.

## Consequences

The link grants no access and makes no decision about a request. Removing it leaves the project,
underlying sources and audit intact. An unavailable link can still be removed. A person who
already has access to a project can still find its ordinary evidence independently.
There is no automatic promotion into shared knowledge, skills or workflows.

See [Copilot](../../modules/copilot/README.md), the [server scenarios](../../apps/api/src/pending-changes-bp60.test.ts)
and the [review screen test](../../tests/agent-review.spec.ts).
