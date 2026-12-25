+++
id = "01M97F8Z0QZCRJJGJNA88MA93C"
title = '`by_hand "rules/**"`: a step in which a person edits a file that the program reads'
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-07T05:22:54Z"
updated = "2026-12-25T01:37:14Z"

[[links]]
kind = "blocks"
target = "01M977NJDAFTXJSX50XN396TH0"

[[acceptance]]
text = "Design: a core realization clause manual because=REASON in an impl body (precedent: verified_by manual because=, grmb-spec 4) counts as the realization for PLAN004 and exempts an impl whose only realization is manual from PLAN007; valid only on a step owned by a human actor (MDL000 elsewhere)."
bound = false

[[acceptance]]
text = "PLAN003 and PLAN005 stay: the human step still needs an impl (impl actor.step for * with the manual realization) and its own evidence row (PM048 already tracks manual evidence attestations), so a human step is named, owned and evidenced."
bound = false

[[acceptance]]
text = "Touch list: grmb-spec grammar and formatter/roundtrip corpus (grimble-model parse/plan.rs, fmt), PlanNode realization clause kinds, grimble-bind plan.rs PLAN004 and affordance_ob PLAN007, rule pages, use-case-modeling.md (drop the paragraph saying human edit steps are not modeled), design/usecases/*.grmb to model the human edit steps."
bound = false

[[acceptance]]
text = "Not implemented in the round-19 pinch-point pass: it adds a grammar word, so it needs a decision record and the spec change first."
bound = false

[[acceptance]]
text = "Stands in a step of a person or another system, where `ui` would stand; next to `ui`, `cli` or `api` it is refused"
bound = false

[[acceptance]]
text = "No file matches: the usual Error for an empty place"
bound = false

[[acceptance]]
text = "PLAN048: no later step of the scenario reads such a file; the message says so in full. A path put together at run time is Unresolved"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++
