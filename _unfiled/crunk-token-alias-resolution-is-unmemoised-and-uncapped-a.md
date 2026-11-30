+++
id = "01M8MRHCYFGMK0RF3AEJT6RCJR"
title = "crunk token alias resolution is unmemoised and uncapped; a token file that fails to compile is only a WARN"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T22:59:14Z"
updated = "2026-11-30T06:35:33Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a token file that does not compile, when checked, then an error finding is reported."
bound = true
+++

Memoise alias resolution with a depth cap and clear error; surface a token compile failure as an error finding. No story: audit-driven bug fix of existing crunk behaviour.
