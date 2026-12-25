+++
id = "01M3ZX82BG2ZK7WG4G7RPWPGD2"
title = 'A missing ticket branch and the causes of "cannot tell", in words'
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M3ZX76ZV963F3AXRKJ8F744N"
reporter = "lognd"
created = "2026-10-03T03:34:41Z"
updated = "2026-12-25T14:47:31Z"
idempotency_key = "m2-diag-moments-state"
labels = ["milestone:2", "area:diagnostics", "no-story"]
scope = ["crates/frob/src/init.rs", "crates/frob-ledger/src/error.rs", "crates/gob-diagnostics/src/reason_words.rs"]

[[acceptance]]
text = "Given a clone without the ticket branch, when a ticket command runs, then the answer says so and has `next: frob sync`"
bound = false

[[acceptance]]
text = "Each cause of a place that cannot be judged (unresolved-edge, opaque-value, ...) has one sentence that says what would decide it"
bound = false
+++

Implements diagnostics.md section 5 (rows 1, 2, 5, 7).

First run without frob.toml prints what the tool is in two sentences and the one init command; a missing ledger branch prints `note: tickets live on the branch frob-tickets` and `help: git fetch origin frob-tickets`; each Unresolved reason code is explained in words with the exact annotation or capability that would decide.

no-story: internal engineering task in frob; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.

Why this text is new: The first run says it already; left are the missing branch and one sentence for each cause. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
