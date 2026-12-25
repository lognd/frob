+++
id = "01MAPTA65VKWYB79PSN7R880N0"
title = "One place to set a rule: `[rules.ID]`"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:07Z"
updated = "2026-12-25T14:40:07Z"
idempotency_key = "open-2026-12-L13"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "crates/gob-rules/src/settings.rs", "crates/grimble-check/src/config.rs", "crates/frob-check/**", "frob.toml"]

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[links]]
kind = "blocked-by"
target = "01MAPTA5HNWHP5M4QYD5B25CD6"

[[acceptance]]
text = "An unknown id, knob, table column or type is GRL032 at that line with the nearest name"
bound = false

[[acceptance]]
text = "`enabled = false`, a looser knob and `exclude` need `because`; `exclude` takes files out of the judging and leaves them in the graph"
bound = false

[[acceptance]]
text = "`enabled = true` switches on a rule that ships switched off; `check --only ID` runs it once and switches on no pack"
bound = false

[[acceptance]]
text = "`table layer(...) from config` reads the rows `[[tables.layer]]` and nothing else, for a shipped rule as well; a table without a row is `vacuous`; no row of a pack can be dropped"
bound = false

[[acceptance]]
text = "The two groups of D56 cannot be switched off (the rules that stand for WCAG A and AA, and the rules that guard the checks), and the message names the way out of each"
bound = false

[[acceptance]]
text = "`[[tables.NAME]]` also fills a table that a shipped rule declares; every column is there, or it is GRL032"
bound = false
+++

`enabled`, `exclude`, `budget`, for a hint `quiet_below`, the knobs of the rule and `because`, the same for shipped rules, packs and own rules. Lists of a project stand as `[[tables.NAME]]`.

Words: enabled, exclude, because, tables.

Rules: GRL032.

Takes away: `[grimble] composition`, `[grimble] reach, require_ledger, rename_min_tokens, strict, unknowns`, `[grl] disable, enabled, only, paths`.

Decided in D56 (docs/design/shared/open-points-2026-12/03-language.md#d56). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L13.

no-story: the story behind it is the decision page; this ticket builds one part of it.
