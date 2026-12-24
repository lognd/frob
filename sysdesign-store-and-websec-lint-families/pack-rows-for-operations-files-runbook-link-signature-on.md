+++
id = "01MAN779T59KBM0NCVZ1YX7CBQ"
title = "Pack rows for operations files: runbook link, signature on what is published"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTCHWCT8EHXTRFS62YRSH"
reporter = "lognd"
created = "2026-12-24T23:47:15Z"
updated = "2026-12-24T23:47:15Z"
idempotency_key = "review-2026-12-N28"
labels = ["no-story"]
scope = ["packs/grimble-sysdesign/**", "crates/grimble-ci/**", "design/**"]

[[acceptance]]
text = "Both rows fire on a fixture and are silent on a good file"
bound = false

[[acceptance]]
text = "release.yml passes JOB002 or has an accept with a date"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

MON003: an alert named in the model has no runbook link, or the link is dead. JOB002: a publishing job makes no signature or build record (SBOM, attestation) a user could check. Rows in a pack, not words of the language. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D25, D27). No story: a slice of the language design.
