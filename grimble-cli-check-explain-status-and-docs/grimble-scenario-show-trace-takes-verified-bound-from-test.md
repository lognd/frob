+++
id = "01M7ET17HH9HX3SPA2RV6DQ3SW"
title = "grimble scenario show --trace takes verified/bound from test results, not from syntax"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-11-15T05:14:13Z"
updated = "2026-12-25T14:48:01Z"
labels = ["no-story"]

[[acceptance]]
text = "A cited test that did not pass shows as bound"
bound = false
+++

Verified means: passed in the newest commit with complete lists, and test, cited section and named code read the same now; otherwise bound, with the reason.

Why this text is new: `scenario trace` becomes `scenario show --trace`; FL28 defines Verified. Decided in FL28, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl28, #fl23). The old text stands in the history of this ticket.
