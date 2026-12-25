+++
id = "01M61M9EC18DSB04FSVMTBE4QF"
title = "Burn down COH, ERR, MDL008, CI, CAP001, PM032 and PARSE002 findings and switch the rules back on"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M5XETK612GJ5QZZZXBA6CSGY"
reporter = "lognd"
created = "2026-10-28T16:08:01Z"
updated = "2026-12-25T14:46:50Z"
labels = ["no-story"]
scope = ["crates/**", "design/**", ".github/**", "scripts/**", "frob.toml", "packs/core-effects/atoms.toml", "docs/reference/rules/COH002.md"]

[[acceptance]]
text = "Every rule that is left has zero findings or a line in the baseline, and its `[rules.ID] enabled = false` is gone"
bound = false

[[acceptance]]
text = '`typeof import("./x")` as a type argument in TypeScript is read; nobody needs a cast because of the reader'
bound = false
+++

COH004 becomes a hint and needs no burn-down, and PM012 goes. Old debt goes into the baseline.

Why this text is new: D54, D56, FL22, FL27. Decided in D17, D54, D56, FL27 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/03-language.md#d54, #d56; docs/design/shared/open-points-2026-12/04-frob.md#fl27). The old text stands in the history of this ticket.
