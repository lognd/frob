+++
id = "01MB7651J6TPE5RJY4SCH5YVGF"
title = "vmodel slice 7c: [[evidence.runner]] declarations parse and select cases, one item per runner"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-31T23:14:52Z"
updated = "2027-01-01T03:02:37Z"
labels = ["creates:crates/grimble-bind/src/runner.rs", "no-story"]
scope = ["crates/grimble-bind/src/runner.rs", "crates/grimble-bind/tests/it/**", "crates/grimble-bind/src/runner.rs"]

[[acceptance]]
text = "Given a grimble.toml with [[evidence.runner]] tables when parsed then each runner has cases, unit and an optional oracle/compares pair, and oracle without compares (or the reverse) is an error"
bound = true

[[acceptance]]
text = "Given runners and case paths when grouped then the first runner whose cases glob matches selects a case, a stub never counts, an unselected case is reported uncounted, and all cases of one runner are one item"
bound = true
+++

Part of vmodel v2 slice 7 (ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV), evidence-strength.md 4.2. Pure declaration, validation and selection only.

no-story: internal grimble-bind library slice under the slice-7 parent, not a user-visible feature by itself.
