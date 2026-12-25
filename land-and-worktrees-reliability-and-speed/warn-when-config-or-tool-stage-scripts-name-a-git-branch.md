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
updated = "2026-12-25T14:41:08Z"
persona = "a repository maintainer"
capability = "be warned when config names a deleted git branch"
outcome_text = "stale branch names do not silently break tooling"
labels = ["adoption:logand-app", "no-story"]
scope = ["crates/gob-check/**", "crates/frob-land/**", "changelog.d/**"]

[[acceptance]]
text = "Given a tool stage command or frob.toml value naming refs/heads/X and X deleted by land, when frob check runs, then a warning names the stage and the missing branch instead of the stage failing opaquely"
bound = false
+++

logand.app-v2 F-564 (wish): a vmodel script hard-coded a branch that land then deleted; the stage went red main-wide.
