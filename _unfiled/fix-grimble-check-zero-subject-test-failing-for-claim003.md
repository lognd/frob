+++
id = "01MA5J9YD69T2CDTKJSSJJWGXQ"
title = "Fix grimble-check zero-subject test failing for CLAIM003"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-18T21:53:05Z"
updated = "2026-12-19T00:42:45Z"
labels = ["standalone"]

[[acceptance]]
text = "The test passes: CLAIM003 either reports subjects or is exempt where the test's model has no claim; no rule is silenced to pass."
bound = true
+++

Standalone: grimble-check test binding::rules_without_subjects_are_not_applicable_and_never_zero_subject_rows fails on dev-next: CLAIM003 reported zero subjects. Likely from the L11 budgets or L6b claim work, since the L8 builder reproduced it on the base.
