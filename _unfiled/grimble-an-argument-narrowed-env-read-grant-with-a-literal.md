+++
id = "01M8MRTDYYF173MYP80QG525HZ"
title = "grimble: an argument-narrowed env.read grant with a literal argument outside the grant is only a warn-level Unresolved; secret-name list is short"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T23:04:10Z"
updated = "2026-11-30T09:57:14Z"
labels = ["no-story"]

[[acceptance]]
text = 'Given may env.read("HOME") and os.getenv("API_TOKEN") in Must-owned code, when checked, then CAP001 is an Error; given an env var named SESSION_ID below trusted, then the ungranted read is an Error.'
bound = true
+++

The atom row's warn level softened a literal argument mismatch; AUTH, COOKIE, SESSION, PASS, PWD and BEARER names were not secret-class. No story: grimble re-audit finding fix.
