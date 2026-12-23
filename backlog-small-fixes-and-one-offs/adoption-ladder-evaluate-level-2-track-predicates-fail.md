+++
id = "01MA5HPV1SY00HT06BKTEWB76D"
title = "Adoption ladder: evaluate level 2 (Track) predicates, fail closed"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-18T21:42:39Z"
updated = "2026-12-23T18:35:06Z"
labels = ["standalone"]

[[acceptance]]
text = "[adoption] level = 2 is evaluated: predicates tickets.branch and land.used each fail closed (unevaluable counts as unmet); level 3 and above stay refused with the reason recorded in the adoption doc Decisions; corpus fixtures fire and clean; this repository without a level is never judged."
bound = false
+++

Standalone: The adoption ladder judges only levels 0 and 1; any level above 1 fires LADDER001 as unevaluable, so a repository cannot opt in to Track.
