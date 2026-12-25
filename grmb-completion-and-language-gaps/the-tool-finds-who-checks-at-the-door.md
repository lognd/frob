+++
id = "01MAPTAPEFK9P90GK5P7NY6AGA"
title = "The tool finds who checks at the door"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T14:40:24Z"
updated = "2026-12-25T14:40:24Z"
idempotency_key = "open-2026-12-L11"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-caps/**", "crates/grimble-bind/**", "packs/grimble-websec/**"]

[[links]]
kind = "blocked-by"
target = "01MA2YT4F28SV3BR6Z3224BNT8"

[[links]]
kind = "blocked-by"
target = "01MA2YT6CJ2CZZBMR5PS33HS5R"

[[links]]
kind = "blocked-by"
target = "01MANDDNP0VRG3RP54A7B3K1PX"

[[links]]
kind = "blocked-by"
target = "01MAPTA3Z251ASGVCMYYBCD8HT"

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "Sections 3 and 4 of `boundaries.md` hold: the function with a `verify` call is taken, printed by `explain`, and covered by the approval of the boundary; several or none is FLOW005 with one finished `via` line each; one way in that it does not cover is FLOW004"
bound = false

[[acceptance]]
text = '`@login_required` and `passport.authenticate("jwt")` count through their rows'
bound = false

[[acceptance]]
text = '`jsonwebtoken.decode` and `jwt.decode(..., options={"verify_signature": False})` are no check, for a boundary and for a rule alike; an argument that cannot be read is Unresolved'
bound = false

[[acceptance]]
text = '`refuses = "returns"` counts only when a branch reads the answer and one side leaves'
bound = false

[[acceptance]]
text = "A function that a `limit` or an `only` names is no candidate"
bound = false

[[acceptance]]
text = "A new `verify` row needs a yes, and the question shows which ways in count as guarded because of it"
bound = false

[[acceptance]]
text = "ROUTE110 asks its question over `Effect`: a way in that nobody checks and no boundary knows"
bound = false

[[acceptance]]
text = "The row for functions that only unpack a token feeds one rule of the family SEC, `token-unpacked-not-checked`"
bound = false
+++

Rows of the class `verify` name library functions that can refuse. The program finds the own function that every way in passes and prints it; `via` is written only when there are several or none.

Words: verify, refuses, off.

Rules: FLOW004 FLOW005 ROUTE110.

Decided in D55 (docs/design/shared/open-points-2026-12/03-language.md#d55). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L11.

no-story: the story behind it is the decision page; this ticket builds one part of it.
