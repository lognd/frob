+++
id = "01M7EXWG7K34V5QK0JCWWEHDM8"
title = "`entity`, stage 2: the legal states, tied to the enum in the code"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-11-15T06:21:32Z"
updated = "2026-12-25T14:48:20Z"
labels = ["no-story"]

[[links]]
kind = "blocks"
target = "01MADZGZ7EYNRTHZTZS53R1R5B"

[[links]]
kind = "blocks"
target = "01MAN76YE30BEH4AGCCK66Z981"

[[links]]
kind = "blocks"
target = "01MAN76ZT7DGAH2XX1229G9NQE"

[[links]]
kind = "relates"
target = "01M1T07NY7WADPN0G6N1M6NZ7K"

[[acceptance]]
text = "SPEC 19 item 15 closed"
bound = false

[[acceptance]]
text = '`states "file::Enum" { }` parses and formats'
bound = false

[[acceptance]]
text = "The enum and the table differ: ENT003; two entities may share one enum and must cover it together"
bound = false

[[acceptance]]
text = "A state nobody reaches, a state with no way to a final one, a final state with a way out: ENT004"
bound = false

[[acceptance]]
text = "A step that moves the thing with one outcome and leaves another of its outcomes out: ENT005 (not asked of the step that creates it)"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

States stand on `entity`, not on `contract`. Lines: `initial S by STEP.OUTCOME;`, `A -> B by STEP.OUTCOME;`, `final S, T;`. Needs 0AWK372. Decision text: docs/design/grimble/review-2026-12/01-decisions.md (D01).

Why this text is new: The old body and criteria 1 and 2 predate the decision that states stand on `entity` and that transitions name the step. Criteria 4 and 6 already cover parsing and unreachable states. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
