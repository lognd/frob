+++
id = "01MA302HQCVSXD6GHY40646PX3"
title = "units slice 5: kinds and the date instant kind, kind_op table, UNIT006"
type = "task"
category = "todo"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:56:00Z"
updated = "2026-12-17T21:56:00Z"

[[links]]
kind = "blocked-by"
target = "01MA302GTR90HTBSVJ6A70Q0VR"

[[acceptance]]
text = "[[kind_op]] rows in data; a pack adds rows, never rules"
bound = false

[[acceptance]]
text = "UNIT006 with rule page and fixture: a date where a duration is expected, and the reverse"
bound = false

[[acceptance]]
text = "EXC/PM age arithmetic that is ad hoc today uses the table where it can, with identical findings on the corpus"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 4, staging step 5. Blocked-by slice 4 (01MA302GTR90HTBSVJ6A70Q0VR). Kind per unit row and a [[kind_op]] table with lookup-then-fallback semantics; date literal (until=DATE) gets kind instant: date - date = duration, date + duration = date, date + date refused. UNIT006 unit-instant-in-duration-position. Do not split latency/age/timeout kinds (open question 5, no bug motivates it); named counts stay separate bases from slice 1.
