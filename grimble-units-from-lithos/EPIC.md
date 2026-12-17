+++
id = "01MA301RE6MYFGGYAH7Q7Z90ZA"
title = "grimble units from lithos"
type = "epic"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-12-17T21:55:34Z"
updated = "2026-12-17T21:55:34Z"
+++

Bring lithos-style units to grimble per docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Staging (section 5): (1) table and Dim vector replacing the enum, MDL009 unchanged; (2) split MDL009 into UNIT001-UNIT003 with baseline rewrite; (3) exact rational resolution; (4) metric table and UNIT007; (5) kinds and date kind; (6) bracket compound syntax and aliases; (7) intervals only when measured evidence needs them (not scheduled). Each step green on its own. Consumed by: language v3 goal bound ticket.
