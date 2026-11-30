+++
id = "01M8MZAR4WPWDNWAH895T4DJ3Q"
title = "grimble: reconcile spec and binary (colliding rule ids CAP006, MDL020-022; forbid, named slots, grimble 3 do not parse) (audit-16 F12)"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T00:57:56Z"
updated = "2026-11-30T01:59:15Z"
labels = ["no-story"]
+++

The spec and the binary disagree and several rule ids are used twice. Renumbering rule ids changes the published rule set and needs a spec decision, so not done in the hardening pass. No story: internal hardening backlog from audit 16.
