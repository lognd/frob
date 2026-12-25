+++
id = "01MANDDRVJ39MZFBTHBX1JVQD0"
title = "An exception that nothing needs is an error, for every rule"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:38Z"
updated = "2026-12-25T01:35:38Z"
idempotency_key = "review-2026-12-N44"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/gob-rules/**", "crates/grimble-check/**"]

[[acceptance]]
text = "CAP009 fires for an unused `accept`, `exempt` or `link` of any rule, and EXC013 is an Error for exceptions in code"
bound = false

[[acceptance]]
text = "It stays silent when the rule did not run or was Unresolved there: then nobody knows whether the line is needed"
bound = false
+++

The page of CAP009 says it covers every `accept`; the code does it for CAP001 and CAP002 only (crates/grimble-bind/src/caps.rs:5801). In a study of real projects half of all suppressed warnings hid nothing. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D44). No story: a slice of the language design.
