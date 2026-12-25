+++
id = "01MANDDTKV3V6S0BRS5JJEG95V"
title = "The last cuts: nine forms that a better one covers"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:40Z"
updated = "2026-12-25T14:46:32Z"
idempotency_key = "review-2026-12-N45"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-check/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MAN76VDAR02EM75NCR67PVHD"

[[links]]
kind = "blocked-by"
target = "01MANDD7Q83FAQQFK7689GM2Q2"

[[acceptance]]
text = "Each removed form is MDL000 with the new line"
bound = false

[[acceptance]]
text = "`fmt` rewrites `-!>`, `handle` and `impl` by itself"
bound = false

[[acceptance]]
text = "The examples in the pages use the new forms"
bound = false

[[acceptance]]
text = "The rows of the removed rules are struck from grmb-rules.md 14 and 16"
bound = false

[[acceptance]]
text = "`pack` as an item of a model is MDL000, and its message prints the table `[packs.NAME]` for frob.toml"
bound = false
+++

Out: `-!>` and `handle`; `: open`, `closed`, `unknown`, `_`; `chain` with `route`, `call`, `store` and the planned PLAN030 to PLAN034; `impl`; `one_of`, `exclusive`; `alias`; `bound units_used`, `fan_in`, `fan_out`; the planned `taint`; and `pack`, because the config switches a pack and the lock pins it. The table in D45 names what to write instead. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D45). No story: a slice of the language design.

Why this text is new: D57: the item `pack` goes as well. Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). The old text stands in the history of this ticket.
