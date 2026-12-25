+++
id = "01MANVH2N5M7BRKCJKT6KZVN3F"
title = "COH001 does not judge test functions"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T05:42:07Z"
updated = "2026-12-25T05:42:07Z"
idempotency_key = "throughput-2026-12-FN14"
labels = ["no-story"]
scope = ["crates/grimble-check/**", "crates/*/tests/**", "docs/contributing/**"]

[[acceptance]]
text = "COH001 reports nothing for a function marked as a test and nothing under tests/, in every language that has the rule. Product code is judged as before"
bound = false

[[acceptance]]
text = "Its baseline rows and accepts for tests are gone"
bound = false

[[acceptance]]
text = "The 43 `frob:tests` lines that name a function only a sibling calls are removed"
bound = false

[[acceptance]]
text = "The contributor page about tests says: one test, one behaviour, and a name that says which"
bound = false
+++

The owner agreed on 25 December 2026 (question 2 on the first page). 240 tests were cut into 628 pieces to satisfy the rule, and 43 `frob:tests` lines now stand at the wrong piece. COH002, COH003 and COH004 already skip test files, COH002 and COH004 also test functions (`is_test_path` and `is_test_unit` in crates/grimble-check/src/coh_pass.rs). COH001 is the only one of the four that skips neither. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL12).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL12) and 02-tickets.md, key FN14.
