+++
id = "01MA302EQBJCY8G5PFD76E91MQ"
title = "units slice 2: split MDL009 into UNIT001 unit-unknown, UNIT002 unit-dimension-mismatch, UNIT003 unit-bare-number with fix-its"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:55:57Z"
updated = "2026-12-18T01:52:20Z"

[[links]]
kind = "blocked-by"
target = "01MA302DSKXRE1B3664Y611T7C"

[[acceptance]]
text = "UNIT001, UNIT002, UNIT003 exist with rule pages and one conformance fixture each; messages match the templates in the design doc section 2 rank 3"
bound = false

[[acceptance]]
text = "accept UNIT002 on ITEM parks only that failure mode"
bound = false

[[acceptance]]
text = "A baseline rewrite converts existing MDL009 unit accepts/defers to the specific id, MDL009 kept on non-unit arms; the corpus checks clean before and after"
bound = false

[[acceptance]]
text = "Fix-its are literal source and applying them clears the finding"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 3, staging step 2. Blocked-by slice 1 (01MA302DSKXRE1B3664Y611T7C). Each failure mode gets its own rule id, slug, rule page, fixture and fix-it written as literal source (nearest three symbols; both exponent vectors; the slot's base unit for a bare number). MDL009 stays for non-unit arms (lattice pair, bad date, path with ..). UNIT rules are not in GUARD_RULES. Baseline migration pass maps MDL009 plus message prefix to the new id for accept and defer entries.
