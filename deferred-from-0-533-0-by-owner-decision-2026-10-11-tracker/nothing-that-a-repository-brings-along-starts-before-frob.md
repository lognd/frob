+++
id = "01MAPT8SQZK0QVZ65TX67386VG"
title = "Nothing that a repository brings along starts before `frob trust`"
type = "security"
category = "todo"
priority = "high"
points = 3
parent = "01M3ZX76WPYZQ4Q5WDQ72AWMZQ"
reporter = "lognd"
created = "2026-12-25T14:39:22Z"
updated = "2026-12-25T14:39:22Z"
idempotency_key = "open-2026-12-F38"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-exec/**", "crates/frob-check/src/tool_trust.rs", "crates/gob-product/**", "docs/design/shared/security.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = 'Without it tools from outside, generators and hooks are listed as "not started", and `check` says how many files nobody judged'
bound = false

[[acceptance]]
text = """The command lists every program that may start, says "on this computer, for this clone, also as they change on `origin/main`" and asks once. One note in the clone's own git folder holds for all three programs; without a remote it holds for this commit only"""
bound = false

[[acceptance]]
text = "A tool or script that only the branch has is not started, whatever was trusted before"
bound = false

[[acceptance]]
text = "There is no `--yes`: an agent gets `E-TRUST-NEEDS-HUMAN` with the sentence for its user. `--dry-run` prints the list for agents too, `--revoke` takes the answer back"
bound = false

[[acceptance]]
text = "`pack trust`, `[trust]` in the config and every other way to say it go in this change"
bound = false

[[acceptance]]
text = "In a workflow `frob trust --base REF` stands before `frob check --base REF`, allows what the base has, for this job only, and writes no note; `--trust-from` goes"
bound = false
+++

Once per clone and computer, typed by a person on a terminal. What has landed on the default branch may start from then on; what a branch adds may not. The files of the repository cannot say yes for the person who opens it.

Words: trust.

Takes away: `frob pack trust`.

Decided in FL20 (docs/design/shared/open-points-2026-12/04-frob.md#fl20). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F38.

no-story: the story behind it is the decision page; this ticket builds one part of it.
