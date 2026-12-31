+++
id = "01MACYTRXHFWNC1X812Y43KZFB"
title = "Cross-crate use imports as crossing edges; FLOW011 signature resolution"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-21T18:46:40Z"
updated = "2026-12-31T21:57:33Z"
labels = ["standalone"]

[[acceptance]]
text = "A cross-crate use yields a Must Imports edge so FLOW006 sees the dependency; FLOW011 callee signature resolution improved with tests"
bound = true
+++

Standalone: FLOW006 gob_tools_on_crunk/grimble and FLOW011 frob calls crunk/grimble stay required-unresolved in CI
