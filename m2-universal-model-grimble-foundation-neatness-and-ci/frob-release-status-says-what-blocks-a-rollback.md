+++
id = "01MAN777T9ET45TFJG27T6EKPJ"
title = "`frob release status` says what blocks a rollback"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-24T23:47:13Z"
updated = "2026-12-25T14:48:55Z"
idempotency_key = "review-2026-12-N25"
labels = ["no-story"]
scope = ["crates/frob-release/**", "crates/frob/**", "crates/grimble-bind/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9SZ35TS2NWW05GJKTPRV"

[[acceptance]]
text = "Prints everything that blocks going back, each with its file, or `nothing found`; and in both cases the migrations that no model item describes"
bound = false

[[acceptance]]
text = "Never prints `safe`"
bound = false

[[acceptance]]
text = "Messages about `compat` say it in words: old code must be able to read new rows"
bound = false
+++

One more part of the readiness report (crates/frob/src/release_cmd.rs:275), which never fails. Derived from the model: moves made by migration files since the last release, contracts whose `compat` does not let old code read new rows, and steps that reached a `foreign` node. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D26). No story: a slice of the language design. Start after F01 (~GJKTPRV), which rewrites `release status`.

Why this text is new: `release status` gets its new form first. Decided in FL14 (docs/design/shared/open-points-2026-12/04-frob.md#fl14). The old text stands in the history of this ticket.
