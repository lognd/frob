+++
id = "01M47QJ3CHWZBZ6R3QHN4R2XN5"
title = "Shared web language engine: TS/TSX/JSX/CSS/HTML facts in gob for every product (D96)"
type = "epic"
category = "todo"
priority = "high"
reporter = "lognd"
created = "2026-10-06T04:29:06Z"
updated = "2026-12-25T14:46:54Z"

[[acceptance]]
text = "Every child closed or dropped with a reason"
bound = false

[[acceptance]]
text = "frob check, grimble check and crunk check each report at least one finding computed from the shared markup or style capability on a TSX/CSS fixture"
bound = false
+++

Implements docs/design/shared/code-model.md (D96). Facts about what is written in web code (syntax, imports, calls, JSX elements and attributes, CSS declarations, constant values, packages, framework routes) live in gob behind capabilities with Must/May/Unknown honesty and GRL catalog words, so crunk (tokens, A11Y), grimble (graph, WEBSEC, ROUTE) and frob (COV, AFFECT, touched tests) share one engine. First consumer: the owner's platform repository (Python, TS/TSX, CSS, crunk.toml).

Why this text is new: docs/design/language-engines.md is not on origin/dev-next; it was folded into shared (07ac6289bc0), and D96 is in code-model.md. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
