+++
id = "01MAN771V3BTH48CHRD69NG6SN"
title = "Order claims: `A only after B.o` and `A.x leads to B.o`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:07Z"
updated = "2026-12-25T14:44:00Z"
idempotency_key = "review-2026-12-N16"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN772KRWYK1KS95SF27YVDP"

[[links]]
kind = "blocks"
target = "01MAN7775FR34WTMQWBZENKVP7"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "A fallback arm `timeout => guest_code.runs_exercise` breaks `runs_exercise only after scanner.scans.allowed` and is ORD001"
bound = false

[[acceptance]]
text = "A claim whose first step stands on no path is ORD002"
bound = false

[[acceptance]]
text = "In a `repeat`, a check made in one round does not count for the next"
bound = false

[[acceptance]]
text = "When such a claim goes or gets looser, frob asks for a yes to `claim:NAME`, and until the yes the claim of the base is judged"
bound = false

[[acceptance]]
text = "`never A without B` is refused and the message offers both sentences"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false

[[acceptance]]
text = "`system.charges_card only after system.places_order.ok, already` holds when one of the two came before; `only after a.pays.ok, b.packs.ok` needs both; `or` and `and` do not load, and the message prints the line with a comma"
bound = false
+++

Judged on every path of every scenario; the exact rules (loops, inserted steps, left-out outcomes) stand in D06. An outcome may be left out only when the step has a single one. Replaces the open request for `under outage B: never uses STEP`. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D06). No story: a slice of the language design.

Why this text is new: What a list means behind `only after`, and who agrees when a claim goes. Decided in D61 (docs/design/shared/open-points-2026-12/03-language.md#d61). The old text stands in the history of this ticket.
