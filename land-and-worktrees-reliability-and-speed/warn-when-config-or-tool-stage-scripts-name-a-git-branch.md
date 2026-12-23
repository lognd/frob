+++
id = "01M4GWHE6JBZMC08ZS6W1VYNKJ"
title = "Warn when config or tool-stage scripts name a git branch that no longer exists (e.g. after land deletes it); consider a [land] after hook"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-10-09T17:49:24Z"
updated = "2026-12-23T04:08:55Z"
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
