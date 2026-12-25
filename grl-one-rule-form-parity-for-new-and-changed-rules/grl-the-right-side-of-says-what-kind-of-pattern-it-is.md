+++
id = "01MAN7755C6D80HTDCJR2YW0RN"
title = "GRL: the right side of `~` says what kind of pattern it is"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-24T23:47:10Z"
updated = "2026-12-24T23:47:43Z"
idempotency_key = "review-2026-12-N21"
labels = ["no-story"]
scope = ["crates/gob-plan/**", "packs/**", "docs/design/shared/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = '`c.text ~ "TODO"` does not load and offers `= "TODO"` and `/TODO/`'
bound = false

[[acceptance]]
text = "Every shipped rule is migrated without a change in findings"
bound = false

[[acceptance]]
text = "GRL106 runs for project rules only"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

`"quoted"` is a glob as in a model, `/slashed/` a regular expression. GRL107: a quoted text without wildcard, or one that looks like a regular expression. GRL106: a project rule compares `.name`, or another field that holds the name of an item (`serialized_per`), with a name no item has. Knobs and table columns carry a type (`glob`, `regex`, `text`). Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D14). No story: a slice of the language design.
