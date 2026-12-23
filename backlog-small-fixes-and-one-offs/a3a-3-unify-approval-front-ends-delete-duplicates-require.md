+++
id = "01MA5PA7T19XJ3SNFMJD5E4PBF"
title = "A3a-3: unify approval front ends, delete duplicates, require_verdict default true"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-18T23:03:09Z"
updated = "2026-12-23T18:35:06Z"
labels = ["standalone"]

[[acceptance]]
text = "grimble agent_review.rs and --reviewer-agent/--reviewed-digest are gone; [[grant]] uses reviewer/reviewed/verdict; one Tier enum; DRIFT006 and grant liveness use the shared verdict check; base name read from the base side; [review] require_verdict defaults to true"
bound = false
+++

Standalone: A3a-3 of independent approval: one approval path means removing the legacy digest-only front ends and their duplicates
