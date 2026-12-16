+++
id = "01M9NEP7NTKQ0S65MWZ5NJ0154"
title = "A lease holder cannot remove or replace the acceptance criteria it is judged by"
type = "story"
category = "done"
outcome = "wont-fix"
priority = "high"
points = 3
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:02Z"
updated = "2026-12-16T15:06:20Z"
persona = "the ticket author"
capability = "rely on the criteria written with the ticket staying in force while an agent implements it"
outcome_text = "a hard criterion cannot be swapped for an easy one by the party it judges"
idempotency_key = "rules-gate-w1-t3"
scope = ["crates/frob/src/ticket/**", "crates/frob-ledger/src/ops.rs"]

[[acceptance]]
text = "Given a ticket in progress When ticket update with --remove-acceptance or --clear-acceptance runs in the worktree that holds its lease Then the verb refuses and the remedy names a question comment and frob requeue"
bound = false

[[acceptance]]
text = "Given the same ticket When a caller outside the leased worktree removes a criterion with --reason Then it succeeds and the field event records the actor and the reason"
bound = false

[[acceptance]]
text = "Given a ticket in progress When the lease holder adds the no-criteria label or retypes the ticket to chore, docs or epic Then the verb refuses"
bound = false

[[acceptance]]
text = "Given a ticket in progress When the lease holder adds a criterion Then it succeeds"
bound = false

[[acceptance]]
text = "Given a ticket that is not in progress When any caller edits its criteria Then the verb behaves as it does today"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M05; pass 1 C4 and I12). Verified: edit_acceptance in crates/frob-ledger/src/ops.rs has no status or actor check, and the no-criteria label and a retype remove the zero-criteria guard (frob-evidence done.rs, D92). This is the separation key of the decision doc: the check is that the caller is not the lease holder, not that a person is present, so the coordinator can still correct a wrong criterion. Holder identity is actor plus worktree path, as the WIP limit already defines it.
