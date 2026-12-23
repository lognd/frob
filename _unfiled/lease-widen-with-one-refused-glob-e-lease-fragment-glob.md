+++
id = "01MA2NMM74NXAD8NA8Q3Q86VYM"
title = "lease widen with one refused glob (E-LEASE-FRAGMENT-GLOB) applies none of the others"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-17T18:53:38Z"
updated = "2026-12-23T03:34:42Z"
+++

frob lease widen with several globs where one is refused applies none; unclear which of ticket update --add-scope and lease widen the land check reads. Make it atomic with a clear message or apply the valid ones and name the refused one. Source: lithos mail 20261215T093613Z.
