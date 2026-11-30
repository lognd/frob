+++
id = "01M8MRHBBA28ZWPCP8D5NQ7YBA"
title = "crunk scene dialect rejects inline text tags and paint-only properties, repeats the unsolved message per rule"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T22:59:12Z"
updated = "2026-11-30T06:34:45Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a scene with <strong> and cursor:pointer, when checked, then neither is flagged and the unsolved message prints once per scene."
bound = true
+++

SCENE dialect rejects strong/em/br/select/table/etc. and paint or interaction properties (text-transform, cursor, visibility ...), and prints the long unsolved message once per rule. Also: SCENE006 flags void elements, an unterminated tag reports 'no elements', and the parse cap disagrees with the SCENE005 doc. No story: audit-driven bug fix of existing crunk behaviour.
