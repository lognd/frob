+++
id = "01M8MYGK6VP15DVFY43D3DG495"
title = "Grimble audit batch: accept hygiene, horizon ceiling and env narrowing fixes"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T00:43:38Z"
updated = "2026-11-30T06:37:47Z"
labels = ["no-story"]

[[acceptance]]
text = "Given the accept hygiene, horizon ceiling and env narrowing hardening when checked then an accept for an already-covered use is CAP009, an accept inside a policy is an error, aliased and computed env reads below trusted are errors, and a weakened policy shows a header"
bound = true
+++

No-story: internal grimble audit hardening, no user story applies. Covers CAP009 hit crediting, accept_max_days ceiling, and the follow-up audit fixes.
