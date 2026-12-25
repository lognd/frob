+++
id = "01M4052VPY02N0B9G461J6PKS1"
title = "Credentials environment restricted to the default branch: doctor checks through the API"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01M3ZX77302X3HQF4Z4P7WC0WS"
reporter = "lognd"
created = "2026-10-03T05:51:39Z"
updated = "2026-12-25T14:41:51Z"
idempotency_key = "m2-mirror2-creds-doctor"
labels = ["milestone:2", "area:mirror", "no-story"]
scope = ["crates/frob/src/doctor_mirror.rs", "crates/frob-mirror/src/envcheck.rs"]

[[links]]
kind = "blocked-by"
target = "01M3ZX85DAD1HTEWWBMSB05K03"

[[acceptance]]
text = "An unrestricted environment or an App key as repository secret is an Error"
bound = false

[[acceptance]]
text = "An unreachable API is Unresolved"
bound = false
+++

Only the GitHub App key lives there; there is no marker keyring.

Why this text is new: The mirror has no key of its own: marker key, kid and key ring go. Decided in FL18 (docs/design/shared/open-points-2026-12/04-frob.md#fl18). The old text stands in the history of this ticket.
