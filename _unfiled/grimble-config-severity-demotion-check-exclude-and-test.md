+++
id = "01M8MA2ZJGJEFR9XCXJD2HPPJ0"
title = "grimble: config severity demotion, check exclude and test_ filenames weaken policy silently"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T18:46:41Z"
updated = "2026-11-30T06:36:45Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a config severity demotion, a check exclude hitting owned files or a test-looking file name when grimble check runs then the weakening is reported and a capability rule cannot be switched off"
bound = true
+++

F5: print header; CAP not demotable; test profile via model selector only. (no parent story: found by security audit 16, report at scratchpad audit-16/report.md.)
