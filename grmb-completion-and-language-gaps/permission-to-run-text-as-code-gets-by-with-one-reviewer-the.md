+++
id = "01MAN76PHTZHZZYFFHEN7SW2D4"
title = "Permission to run text as code gets by with one reviewer: the rule looks for `eval`, the name is `code.eval`"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:46:55Z"
updated = "2026-12-24T23:46:55Z"
idempotency_key = "review-2026-12-N30"
labels = ["no-story"]
scope = ["crates/gob-lock/src/approval.rs", "crates/grimble-bind/**", "crates/grimble/tests/it/ack_grants.rs", "crates/grimble/embedded/docs/reference/rules/CAP005.md", "docs/reference/rules/CAP005.md"]

[[acceptance]]
text = "A grant of `code.eval` is class grant-high on every node, and one approval does not cover it (landed on dev-next)"
bound = false

[[acceptance]]
text = "A test in grimble-bind looks up every name of GRANT_HIGH_ATOMS in the registry, so that a rename breaks the test and not the rule (landed on dev-next)"
bound = false

[[acceptance]]
text = "A grant that covers `code.eval` under another name has the same class (landed on dev-next)"
bound = false
+++

**The fix has already landed on dev-next** (adapted: the review text says it is on the branch `fix/code-eval-two-reviewers`; the repository has moved on). The two commits as they stand on dev-next: `c4d1865653d` (require two reviewers for a grant of code.eval; the branch's `bf1dab07d19`) and `0f647f48d32` (class a grant by the atom it covers, not its spelling; the branch's `7b44bd04e48`). Left to do: a changelog entry with `frob ticket fragment`, and the fix reaching experimental and main. The first commit puts the registry's name into `GRANT_HIGH_ATOMS` (crates/gob-lock/src/approval.rs); the ruling is l9-l12.md:27. The second takes the class from what a grant covers: with a pack in the repository that declares core names, `own::code.eval`, `code` and `own::process` got by with one reviewer too. No model in the repository grants `code.eval`; elsewhere, one that a single reviewer approved reads under-tier until a second one signs. Found on the way and not fixed: the check's own pack loader (crates/grimble-check/src/packs.rs) takes a pack that declares a core name, and a pack prefix skips MDL008, so `may own::process` passes where `may process` is refused. That needs a ticket of its own. No story: a bug in an existing rule.
