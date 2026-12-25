+++
id = "01MANDE06G845K2P44V9EDE64N"
title = "The plan of work stays in the ledger: a design row says only what it `delivers`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:46Z"
updated = "2026-12-25T14:44:44Z"
idempotency_key = "review-2026-12-N48"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "design/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAH5QFR9VXQYX4D7KJJ9WAQ3"

[[links]]
kind = "blocked-by"
target = "01MAN76TSE447GV9K2G3DA91F7"

[[acceptance]]
text = "The four clauses are MDL000, and each message names the option of `frob ticket new` that takes its place (`--implements`, `--blocked-by`, `--points`, `--label`)"
bound = false

[[acceptance]]
text = "`delivers rule A, B;` takes a list"
bound = false

[[acceptance]]
text = "An item with a `sorry` line counts as unfinished and is listed with what is owed; a release stops at it"
bound = false

[[acceptance]]
text = "The rows of design/plan/language-v2.grmb keep `ref`, `satisfies` and `delivers`. Order, size and lane go to the tickets of the slices that are still open. The 8 rows that deliver nothing go"
bound = false

[[acceptance]]
text = "`grimble status --view plan --json` still lists the rows with their state"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false

[[acceptance]]
text = "`frob owner` lists each `sorry` whose `owner=` is a person, with its item, its reason and its date"
bound = false

[[acceptance]]
text = "A `planned` or a `sorry` without `ticket=` belongs to the open ticket that `implements` the item, and `ticket show` lists it there"
bound = false

[[acceptance]]
text = "`ticket=` goes from `sorry` and `planned`; `because`, `owner` and `until` stay"
bound = false
+++

Out of the model: `ticket`, `after`, `size S` and `lane E` on a design row, and the planned `open`, `audit`, `finding` and `page` as a row of the register. In: `sorry because= owner= ticket= until=;` as a line of every item, for what is not decided yet. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D48). No story: a slice of the language design.

Why this text is new: FL26: who owns a `sorry`, and where the open questions stand. Decided in D48,FL26 (docs/design/grimble/review-2026-12/01-decisions.md#d48; docs/design/shared/open-points-2026-12/04-frob.md#fl26). Takes away: `[vmodel] task_id_pattern`. The old text stands in the history of this ticket.
