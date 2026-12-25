+++
id = "01MAPTA9EAWZSSBWQ8FBEFMYXZ"
title = "GRL: missing equals nothing, unreadable is Unresolved and names the place"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:10Z"
updated = "2026-12-25T14:40:10Z"
idempotency_key = "open-2026-12-L03"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-plan/**", "crates/gob-ir/src/eval/**", "packs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA8SV9BCK7N7EB09TZS3N"

[[acceptance]]
text = "The table of D50 (six calls, two conditions) is a test"
bound = false

[[acceptance]]
text = "An argument given by position is found under the name of its parameter; a default that stands in the library's row (`[[signature]]` with `lang`, `names`, `params`, `defaults`) or in our own function is used when the argument is left out, and a written `None` is missing. Without names in the row the cause is `no-params`, once per library function, and only where a rule names that function"
bound = false

[[acceptance]]
text = "`<`, `>`, `+`, `-`, `*` on a field that may be missing is GRL030 until `exists x.f and` or `no x.f or` stands before them, and the message prints both lines"
bound = false

[[acceptance]]
text = 'An Unresolved line says what could not be read and where: "`**options` is put together at run time (shop/app.py:38)"'
bound = false

[[acceptance]]
text = "A rule that compares such a field without an example that leaves it out is GRL011; SEC102 reports a bare `set_cookie`"
bound = false

[[acceptance]]
text = "One certain violation is an Error although other candidates are undecided; `count` over undecided things is a range and holds only when it holds at both ends"
bound = false

[[acceptance]]
text = "A comment that claims a call never makes an Error. If the rule is broken only with it, the result is Unresolved with the cause `assumed`; if it is fine only with it, it is clean by day and Unresolved at a release"
bound = false

[[acceptance]]
text = "A file that does not parse is one Unresolved, `parse-error`, for all rules together"
bound = false

[[acceptance]]
text = "`c.arg0`, `c.kw.NAME`, `k.value` and `e.attr.NAME` are compared without quotes, `.text` is what stands in the file; `c.arg0.shape` has the six values of D50 and also knows template strings of TypeScript"
bound = false

[[acceptance]]
text = "Of a text of which only the beginning is known a pattern that fits whatever follows is yes, one that can no longer fit is no, and the rest is undecided: the three examples of D50 are a test"
bound = false
+++

One answer for both cases, in one function that every comparison uses. Today the pages say false in one place and unknown in another, and the program says true.

Rules: GRL011 GRL030.

Decided in D50 (docs/design/shared/open-points-2026-12/03-language.md#d50). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L03.

no-story: the story behind it is the decision page; this ticket builds one part of it.
