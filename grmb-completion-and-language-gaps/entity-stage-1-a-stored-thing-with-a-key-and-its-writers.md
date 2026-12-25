+++
id = "01MAN76WZVZRMN20HZW0AWK372"
title = "`entity`, stage 1: a stored thing with a key and its writers"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-24T23:47:02Z"
updated = "2026-12-25T01:20:08Z"
idempotency_key = "review-2026-12-N09"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-check/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M7EXWG7K34V5QK0JCWWEHDM8"

[[links]]
kind = "blocks"
target = "01MA2YT3JP777WNZQ9W1ACG99Y"

[[links]]
kind = "blocks"
target = "01MAN76XR360BQ81BXAWCNZEQ6"

[[acceptance]]
text = "The item parses, formats and appears in `explain` and in the graph export"
bound = false

[[acceptance]]
text = "`key` must be a field of the contract"
bound = false

[[acceptance]]
text = "`reads only payout, account;` on a flow resolves each entity to its table"
bound = false

[[acceptance]]
text = "`bound writers` is MDL000 and points to `only X writes`"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

`entity N { in node X; holds C; [code_name "table";] key FIELD; only X, Y writes; }`. The node it lives in is not a writer: its own files are the schema and the migrations. `shared` stays for a variable inside one process; the page says which question decides: which lock guards it, or what may happen to it? Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D01, D03). No story: a slice of the language design.
