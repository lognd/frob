+++
id = "01MAN76XR360BQ81BXAWCNZEQ6"
title = "Truths about a stored thing: `invariant` inside `entity`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-24T23:47:03Z"
updated = "2026-12-25T14:48:14Z"
idempotency_key = "review-2026-12-N10"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MA2YT6CJ2CZZBMR5PS33HS5R"

[[links]]
kind = "blocks"
target = "01MAN77380MTGH2H1MR5ECTCH9"

[[links]]
kind = "blocks"
target = "01MAN776H38GHKDEKMS1PNTKWX"

[[acceptance]]
text = "Parses, formats, can satisfy a requirement row"
bound = false

[[acceptance]]
text = "Without evidence it is the same finding as a claim without evidence"
bound = false

[[acceptance]]
text = "When an invariant goes or says less, frob asks for a yes to `invariant:ENTITY.NAME`, and until the yes the invariant of the base is judged. A new or a stricter one asks nothing"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

`invariant N "sentence" [satisfies ...] [enforced_by ...] verified_by ... [monitored_by ...];`. `enforced_by` arrives with R07 and `monitored_by` with N23. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D01). No story: a slice of the language design.

Why this text is new: A promise that goes or gets weaker needs a yes under its own name. Decided in D61 (docs/design/shared/open-points-2026-12/03-language.md#d61). The old text stands in the history of this ticket.
