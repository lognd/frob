+++
id = "01M47QSB9W3BVYZ4NPRVX11TG4"
title = "One product front end: shared sibling document, Product trait, registered artifacts (D97)"
type = "epic"
category = "todo"
priority = "high"
reporter = "lognd"
created = "2026-10-06T04:33:11Z"
updated = "2026-12-25T14:48:08Z"

[[acceptance]]
text = "Every child closed or dropped with a reason"
bound = false

[[acceptance]]
text = "crunk/src and grimble/src contain no check, doctor or workspace code beyond their Product impl"
bound = false
+++

Implements docs/design/shared/charter.md section 2.6 (D97). crunk and grimble binaries share 106 of 142 lines in check.rs; three crates build the gob.sibling document and frob-check parses it a fourth way. Move the product-neutral parts down once so every later product or pack instantiates instead of copying.

Why this text is new: docs/design/products.md is not on origin/dev-next; it was merged into the shared specs (29d2d77e233), and D97 is section 2.6 of charter.md. F31 (~VPRDXWY) replaces gob.sibling/1 with gob.sibling/2. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
