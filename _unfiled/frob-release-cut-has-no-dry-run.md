+++
id = "01M9BTVBX73A7Z7NTJES78VQ40"
title = "frob release cut has no --dry-run"
type = "story"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-08T22:02:10Z"
updated = "2026-12-10T15:46:38Z"
persona = "a maintainer preparing a release"
capability = "frob release cut has a dry-run mode"
outcome_text = "I see the plan before anything changes"

[[acceptance]]
text = "Given a workspace with pending fragments, when I run frob release cut --dry-run, then it prints the planned version, changelog and tags and writes nothing"
bound = true
+++
