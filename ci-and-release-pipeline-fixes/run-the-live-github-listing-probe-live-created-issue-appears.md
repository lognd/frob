+++
id = "01M5A4EAXV98RSSZE4G9XNT7VK"
title = "Run the live GitHub listing probe (live_created_issue_appears_in_listing_at_once) with a token"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-10-19T13:08:32Z"
updated = "2026-12-25T14:44:48Z"

[[acceptance]]
text = "The ignored live probe passes against a real repository; its log, seen by a listed reviewer, shows this"
bound = false
+++

GXM4RK4 landed with its live-verification criterion unbound because no token was available. Run: FROB_GH_PROBE_LISTING and FROB_GH_PROBE_NUMBER set, cargo test -p frob-mirror live_created_issue_appears_in_listing_at_once -- --ignored. Record result and fix the listing lookup if it fails.

Why this text is new: The probe is an #[ignore] test run by hand (crates/frob-mirror/src/github/lookup.rs). Under FL28 and FL29 such a run cannot close a criterion; a file that somebody saw, with a listed reviewer, can. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
