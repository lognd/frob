+++
id = "01M48PC2ZS196NARNAWT7EH2BG"
title = "Diagnostic message convention test over the registry and snapshots"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M47QTS14TAZQ67NN2M9NHDJP"
reporter = "lognd"
created = "2026-10-06T13:27:42Z"
updated = "2026-12-25T14:47:48Z"
labels = ["no-story"]
scope = ["crates/gob-rules/**", "crates/gob-diagnostics/**"]

[[acceptance]]
text = "the test scans registry messages and snapshots"
bound = false

[[acceptance]]
text = "an offending message fails naming the rule"
bound = false

[[acceptance]]
text = "Unresolved messages follow their own convention and each Unresolved snapshot has a reason and a remedy line"
bound = false
+++

Port clippy's lint-message convention test: every rule message and rendered finding starts lower-case and has no trailing period , with a shrink-only allowlist. Source: notes/research/rule-testing.md (D103).

no-story: internal engineering task in gob-rules; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.

Why this text is new: docs/design/diagnostics.md is not on origin/dev-next. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
