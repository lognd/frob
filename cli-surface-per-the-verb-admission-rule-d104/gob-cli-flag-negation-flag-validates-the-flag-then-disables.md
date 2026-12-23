+++
id = "01MAFYPJJSFAR40ZEHM7R8JQG5"
title = "gob-cli: flag negation --/flag validates the flag then disables it"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
parent = "01M48Q27GE8C1P6JS1CXKTCQ3S"
reporter = "lognd"
created = "2026-12-22T22:42:06Z"
updated = "2026-12-23T04:27:45Z"

[[acceptance]]
text = "gob-cli accepts --/flag as an ease-of-use way to disable a flag; --help and the tutorial say so"
bound = false

[[acceptance]]
text = "The negated flag is validated exactly as --flag (a bad value still errors with the same format message), then treated as if it was never passed"
bound = false

[[acceptance]]
text = "A negated required flag behaves as if unspecified: the normal missing-required error appears after validation"
bound = false

[[acceptance]]
text = "Tests cover bool, valued, repeated, required, help, version and bare-run cases"
bound = false

[[acceptance]]
text = "Flags --/help and --/version are accepted and are no-ops: nothing is printed for them and the command runs as if the flag were absent, so a bare run still shows the tutorial, hints and next-step breadcrumbs"
bound = false
+++
