+++
id = "01M97F8Z0QZCRJJGJNA88MA93C"
title = "grimble: a manual realization for steps that are a human's own work (PLAN004/PLAN007 force a kind and an affordance)"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-07T05:22:54Z"
updated = "2026-12-23T08:19:56Z"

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
+++
