+++
id = "01M7EXXPCQKCQ0Q0AYNKVQG4S8"
title = "`deprecated until=DATE [replaced_by=REF] because=`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:22:11Z"
updated = "2026-12-25T14:46:41Z"
labels = ["no-story"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01M7EXXP1YXB5DY9WKF73E4B3S"

[[acceptance]]
text = "A new user: DEPR002"
bound = false

[[acceptance]]
text = "The date has passed and somebody still uses it: DEPR003"
bound = false

[[acceptance]]
text = "Nobody uses it: DEPR004, never said of a public `surface`"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

On contracts, steps, pages and nodes; the users of today are pinned in the lock file. Members of a contract come later. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D22).

Why this text is new: The body and criterion 1 speak of removed members and a member diff. D22 decided DEPR002 to DEPR004, and the review says members of a contract come later. Criterion 2 asks for a SPEC text, while criterion 7 and the generated grammar page carry the syntax. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
