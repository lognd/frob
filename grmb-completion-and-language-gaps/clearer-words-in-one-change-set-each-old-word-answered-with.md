+++
id = "01MAN76QYX9ZTB80E24TTZWGSZ"
title = "Clearer words in one change set, each old word answered with the new one"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:46:57Z"
updated = "2026-12-24T23:47:59Z"
idempotency_key = "review-2026-12-N05"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-check/**", "crates/grimble/**", "crates/gob-lock/**", "crates/frob-docgen/**", "design/**", "docs/design/grimble/**", "docs/reference/**"]

[[links]]
kind = "blocks"
target = "01M9X0DP5W0RCTVJ91YFV38CSJ"

[[links]]
kind = "blocks"
target = "01M9X0DV6F571SXG81GNY6546T"

[[links]]
kind = "blocks"
target = "01M9ZY0Y7WWNGPVM6HQFPERYX5"

[[links]]
kind = "blocks"
target = "01MA2YT8G8MKXAAYQCQ7T0248H"

[[links]]
kind = "blocks"
target = "01MAEZ68SR66R01EFW0MKPGQP2"

[[links]]
kind = "blocks"
target = "01MAN76TSE447GV9K2G3DA91F7"

[[links]]
kind = "blocks"
target = "01MAN76VDAR02EM75NCR67PVHD"

[[acceptance]]
text = "Each old spelling is MDL000 and its message prints the finished new line (extend `renamed_word`, crates/grimble-model/src/keywords.rs:138)"
bound = false

[[acceptance]]
text = "A test puts each printed line in place of the old one, exactly as printed, and the file parses"
bound = false

[[acceptance]]
text = "The 15 files under design/ and every example in the pages use the new words"
bound = false

[[acceptance]]
text = "`taken within` on a flow whose target is not of kind `queue` is refused and points to the step; `age` on a flow that reads a queue is refused and offers the two meanings of D30"
bound = false

[[acceptance]]
text = "The approval class `accept-critical` (crates/gob-lock/src/approval.rs:198, read by nothing) goes with the word `critical`"
bound = false

[[acceptance]]
text = "The grammar page is generated from the parser tables; the hand-written EBNF blocks are gone"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

old -> new: `critical;` -> `evidence 2 kinds;` | `fails with {}` -> `fails only with {}` | `only "f"` on a flow -> `calls only`, `reads only`, `writes only` | `key "x"` on a node or a `link` -> `code_name "x"` | `attr delay = Q` -> `taken within Q;` on a flow into a queue | `requirements` -> `need` | `requirement_spec` -> `requirement` | `offers retention = Q` -> `offers retention <= Q` (ruled before, the parser still wants `=`). No aliases: this is before version 1. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D10, D12, D30, D31). No story: a slice of the language design.
