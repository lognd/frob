+++
id = "01M1T07NY3PGV7RMDFK2RH1A9P"
title = 'One fact in two places: `shape "a", "b"` must be the same in both'
type = "security"
category = "todo"
priority = "low"
points = 5
parent = "01M1T07NXSGQEK1JQ4XKQSJFAK"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T01:39:14Z"
aliases = ["T-4035"]
labels = ["v1-cluster:B4", "triage:accepted"]
scope = ["src/frob/graph/dsl.py"]

[[acceptance]]
text = "given a design note settling the directive syntax and how it resolves a target in a different language/grammar, when this ticket's design step completes, then the note is attached before implementation, and it explicitly states whether Caddyfile has any grammar to parse against yet"
bound = false

[[acceptance]]
text = "given two frob:mirror-linked constants whose literal values diverge, when frob check runs, then the mismatch is flagged"
bound = false

[[acceptance]]
text = "FLOW022: a constant, an enum or a record differs; the message shows both"
bound = false

[[acceptance]]
text = "FLOW023: one place is generated from the other or imports it: take it out"
bound = false

[[acceptance]]
text = "Names are compared as they are sent; camelCase is not guessed"
bound = false

[[acceptance]]
text = "The case X0QQ0NM H4-5 is a fixture"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

Item 7. VERIFIED: git grep for frob:mirror across tickets/ shows it was proposed in T-3928's body (frontend-unique item, "a frob:mirror directive asserting literal equality across languages") but never filed as its own child ticket -- I deferred it in that decomposition pass for budget reasons and said so explicitly. This item supplies the second, stronger motivating case, so filing it now under T-4025 rather than going back to add it to T-3928; do not file a third ticket for the same construct.

FINDING THIS WOULD HAVE CAUGHT: THE CADDYFILE BLIND SPOT PRODUCED A REAL OUTAGE, not spec drift. It was filed as harmless at the time because no consumer of the relevant value existed yet; the consumer then landed on a DIFFERENT branch in a DIFFERENT language, and nothing connected the two -- a cross-language constant pair (a value in the Caddyfile's config language and its counterpart in application code) silently diverged with no mechanism watching either side for the other. This is a MEASURED INSTANCE of the exact cross-language desync T-3928 already records as the motivating case for frob:mirror, and CLAUDE.md's own "two copies of a rule is a bug waiting to desync" made checkable.

Proposed: frob:mirror <path>::<identifier> (or equivalent) asserting literal equality between a constant in this file and a named constant in another file/language, checked at frob check time regardless of language grammar boundaries -- needs no taint analysis, just two literal values compared. Note this also depends on Caddyfile getting SOME frob grammar (already tracked: T-3928's shell-grammar-plus-policy-catalogue ticket, T-3955, covers ops/**.sh; Caddyfile itself has no tracked grammar effort yet -- flag that gap explicitly in this ticket's design step rather than assuming Caddyfile parsing is free.
