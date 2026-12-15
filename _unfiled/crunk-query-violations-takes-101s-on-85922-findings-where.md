+++
id = "01M9NMGGDN3KVBCR012E8HEQ01"
title = "crunk query violations takes 101s on 85922 findings where check takes 3.5s"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-12-12T17:23:47Z"
updated = "2026-12-15T15:34:29Z"
labels = ["no-criteria"]
+++

Pilot 12g. A 1.6 MB sheet with 20000 rules gives 85922 findings. check --text 3.5s, query violations 101s. Looks quadratic in the findings count.
