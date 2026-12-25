+++
id = "01MA2YT4F28SV3BR6Z3224BNT8"
title = 'Who may: `only WHO else OUTCOME enforced_by "guard"` on steps and pages'
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-17T21:33:55Z"
updated = "2026-12-25T14:41:57Z"
labels = ["blocked-on-owner"]

[[links]]
kind = "blocks"
target = "01MA2YT6CJ2CZZBMR5PS33HS5R"

[[links]]
kind = "blocks"
target = "01MAN77139HQS2ZQQYQYE7EAYX"

[[links]]
kind = "blocks"
target = "01MAN772KRWYK1KS95SF27YVDP"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01MA2YSX9H95CRRS2H5TRB622R"

[[acceptance]]
text = '`only WHO else OUTCOME enforced_by "guard"` parses, formats and stands in a corpus fixture'
bound = false

[[acceptance]]
text = "On some path the last actor before it is somebody else: WHO001"
bound = false

[[acceptance]]
text = "No guard named, or the step's code never calls it: WHO002"
bound = false

[[acceptance]]
text = "A listed actor never gets there: WHO003"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

Source docs/design/grimble/platform/stress-findings.md finding F-04. Decided: the line is `only WHO else OUTCOME enforced_by "guard"`.

Why this text is new: The owner's yes of 17 December stands (D-list of the review); nothing blocks it any more. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
