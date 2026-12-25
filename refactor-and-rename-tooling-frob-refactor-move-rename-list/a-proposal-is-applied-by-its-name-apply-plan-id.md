+++
id = "01MAPTAJNCX1X63Y5319VB48QF"
title = "A proposal is applied by its name: `--apply-plan ID`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTJ2NCAX650MRVG86D4QQ"
reporter = "lognd"
created = "2026-12-25T14:40:20Z"
updated = "2026-12-25T14:40:20Z"
idempotency_key = "open-2026-12-F23"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-cli/**", "crates/grimble/src/shrink_cmd.rs", "crates/frob/src/plan_cmd.rs", "crates/frob/src/refactor_*.rs", "crates/frob-pm/src/cycle/plan.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT9K8Z2Z8ZDQ20HVMJ8Y1K"

[[acceptance]]
text = "If question, inputs or result changed it is `E-PLAN-STALE`, the new proposal is printed and nothing is written"
bound = false

[[acceptance]]
text = "`refactor` refuses files with uncommitted changes (`E-PLAN-DIRTY`), never commits, and prints the `git restore` line"
bound = false

[[acceptance]]
text = "All other commands that write take `--dry-run`"
bound = false
+++

`shrink`, `ticket plan`, `cycle plan`, `refactor move` and `refactor rename` print a proposal and its ID and write only with that ID.

Words: --apply-plan.

Takes away: `frob doc remap`, `frob cycle plan` `--apply`, `frob refactor move` `--apply` `--plan-digest`, `frob refactor rename` `--apply` `--plan-digest` `--source-done`, `grimble shrink` `--apply`.

Decided in FL24 (docs/design/shared/open-points-2026-12/04-frob.md#fl24). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F23.

no-story: the story behind it is the decision page; this ticket builds one part of it.
