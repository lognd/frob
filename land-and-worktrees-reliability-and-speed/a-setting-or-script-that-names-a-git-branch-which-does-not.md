+++
id = "01M4GWHE6JBZMC08ZS6W1VYNKJ"
title = "A setting or script that names a git branch which does not exist is reported when it is read"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-10-09T17:49:24Z"
updated = "2026-12-25T14:48:11Z"
persona = "a repository maintainer"
capability = "be warned when config names a deleted git branch"
outcome_text = "stale branch names do not silently break tooling"
labels = ["adoption:logand-app", "no-story"]
scope = ["crates/gob-check/**", "crates/frob-land/**", "changelog.d/**"]

[[acceptance]]
text = "A stage or a `[git]` setting that names a branch which does not exist is a finding at that line"
bound = false

[[acceptance]]
text = "A branch that only the remote has is fine"
bound = false
+++

No hook after a landing. A finding in the check, for `[git]` settings and for programs of a stage.

Why this text is new: Decided on 25 December 2026. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
