+++
id = "01MB7Z0PR9ZRSF1T7TN8YCNGN9"
title = "Refresh the release guide: configured base branch, placeholder version, isolated-clone cut lessons"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T06:29:25Z"
updated = "2027-01-01T09:33:44Z"
labels = ["standalone"]
scope = ["docs/contributing/release.md"]

[[acceptance]]
text = "Given the release guide, when an owner cuts a release from a dirty primary checkout, then it says to cut in an isolated clone with git identity set, how to override a superseded-CI not-ready, how to transplant the cut events to the real ledger, and to merge the base back into working"
bound = true
+++

## Start here
docs/contributing/release.md: replace hard-coded branch names and the 0.533.0 example, and add the isolated-clone cut lessons from 0.533.13.

Standalone: doc refresh, no epic
