+++
id = "01MANDDC3JF1NMRR3K8GZ1F15P"
title = "The label moves from the flow to the contract, and a field may have its own"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:25Z"
updated = "2026-12-25T01:39:25Z"
idempotency_key = "review-2026-12-N36"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "design/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M1T07NY3PGV7RMDFK2RH1A9P"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01MAN76QYX9ZTB80E24TTZWGSZ"

[[links]]
kind = "blocked-by"
target = "01MAN76TSE447GV9K2G3DA91F7"

[[acceptance]]
text = "`sends Pii contract c` and `holds contract c` are MDL000 and print the finished new line"
bound = false

[[acceptance]]
text = "FLOW001 and FLOW013 read the labels of the contract and of its fields"
bound = false

[[acceptance]]
text = "A line for a field that the shape does not have is an Error, and so is a line that lowers the label without `because=`"
bound = false

[[acceptance]]
text = "The models under design/ are moved over: a contract gets the label its flows had, the higher one where two flows disagreed"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

`contract account_row : Pii { shape "..."; password_hash : Secret; account_id : Internal because="..."; }`, and then only `sends account_row;` and `holds account_row;`. For a flow the record counts as everything in it. A flow without a contract keeps its label. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D36, D23). No story: a slice of the language design.
