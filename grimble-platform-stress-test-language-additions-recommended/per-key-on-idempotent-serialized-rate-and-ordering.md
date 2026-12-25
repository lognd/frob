+++
id = "01MA2YT3JP777WNZQ9W1ACG99Y"
title = "`per KEY` on idempotent, serialized, rate and ordering"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2YS8N6W74EXAMN6Z50EWW1"
reporter = "lognd"
created = "2026-12-17T21:33:54Z"
updated = "2026-12-25T01:20:56Z"
labels = ["blocked-on-owner"]

[[links]]
kind = "blocks"
target = "01MAN76ZT7DGAH2XX1229G9NQE"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01MA2YSX9H95CRRS2H5TRB622R"

[[acceptance]]
text = "If adopted: spelling, rule, rule page and a corpus fixture (Codeville example) land and frob check is clean; if dropped: reason recorded and ticket dropped"
bound = false

[[acceptance]]
text = "`idempotent per (booking.patient_id, slot)` parses; an unknown KEY is MDL006"
bound = false

[[acceptance]]
text = "`exclusive` is MDL000 and points to `serialized per`"
bound = false

[[acceptance]]
text = "The request does not carry the key field: ENT010"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

Source docs/design/grimble/platform/stress-findings.md finding F-03. Blocked on owner decision 01MA2YSX9H95CRRS2H5TRB622R.
