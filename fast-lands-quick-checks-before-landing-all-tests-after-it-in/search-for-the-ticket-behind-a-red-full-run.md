+++
id = "01MANH3B9WRKY7XYEA1ZWS7PY0"
title = "Search for the ticket behind a red full run"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:51Z"
updated = "2026-12-25T14:48:49Z"
idempotency_key = "throughput-2026-12-FN13"
labels = ["no-story"]
scope = [".github/workflows/**", "crates/frob-release/**", "crates/frob-land/**"]

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "Given a test that broke with the third of five tickets, when the search ends, then it names that ticket, after one round of at most 12 small jobs"
bound = false

[[acceptance]]
text = 'Given a test that fails everywhere or nowhere, when the search ends, then it says "cause not found" and lists who comes into question'
bound = false

[[acceptance]]
text = "Time limits, command timing and tests that passed on the second try are never blamed"
bound = false

[[acceptance]]
text = "The result is a comment on the ticket and a line in `frob status --view landing`"
bound = false
+++

`find_culprit` (crates/frob-release/src/culprit.rs) gives the range. The failing test then runs alone at each untested ticket it can reach. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL7).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL7) and 02-tickets.md, key FN13.

Why this text is new: FL30: the view has another name. Decided in FL7,FL30 (docs/design/shared/throughput-2026-12/01-design.md#fl7; docs/design/shared/open-points-2026-12/04-frob.md#fl30). The old text stands in the history of this ticket.
