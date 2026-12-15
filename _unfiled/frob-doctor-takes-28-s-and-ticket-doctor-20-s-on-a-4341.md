+++
id = "01M9Q0TS5V9HJX1KY3CSDHQA04"
title = "frob doctor takes 28 s and ticket doctor 20 s on a 4341-ticket ledger, and doctor prints one raw JSON WARN line per ticket whose land commit is absent"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-13T06:18:21Z"
updated = "2026-12-15T15:35:58Z"
labels = ["no-criteria"]

[[acceptance]]
text = "frob doctor on a 4000-ticket ledger finishes in a few seconds; absent land commits yield one aggregated warning, not one per ticket"
bound = false
+++

Repro (debug build, cwd = this repo, 4341 tickets, ~4000 done): 'frob doctor --json' 27.7 s, 'frob ticket doctor --json' 19.7 s, vs 'ticket list' 0.6 s, 'board' 1.0 s, 'stats' 1.8 s. frob_land::divergence::diverged_lands (crates/frob-land/src/divergence.rs) does a gix rev_parse + merge_base(land.commit, remote_base) per done ticket, each walking history of a 32k-commit repo; the fix is one ancestor-set walk of remote_base then O(1) membership per ticket (or a bounded/--deep opt-in). Also the 'recorded land commit is not in this clone' tracing::warn! fires once per ticket (147 raw JSON log lines on stderr in a human run, no -v given): aggregate to one 'N land commits absent from this clone' warning. Related but distinct from the 0.87 s ticket-doctor target ticket 8QMZ57 (that figure is on a small ledger).
