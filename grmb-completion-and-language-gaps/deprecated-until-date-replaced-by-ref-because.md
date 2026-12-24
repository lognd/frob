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
updated = "2026-12-24T23:47:49Z"
labels = ["no-story"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01M7EXXP1YXB5DY9WKF73E4B3S"

[[acceptance]]
text = "Each of the three Error cases has a fixture"
bound = false

[[acceptance]]
text = "Syntax documented in SPEC"
bound = false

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

Research: ~/projects/frob-research-lifecycle.md rec 2 (G03). Removal of a never-deprecated member, removal while a consumer reads it, and deprecation past until with readers are Errors. Depends on member diff.
