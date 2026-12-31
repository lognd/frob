+++
id = "01MADNF99KGBHJJ05CEFNQ5DC7"
title = "Fix COH001/TEST001 frob check errors from CI 50938"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MA2PT5ATN4V1E5KH7P98QESV"
reporter = "lognd"
created = "2026-12-22T01:22:21Z"
updated = "2026-12-31T21:34:25Z"
labels = ["standalone"]

[[acceptance]]
text = "frob check reports no COH001 or TEST001 for config_adoption.rs and gob-symbols signature.rs"
bound = true
+++

Standalone: CI run 50938434222 frob check errors: COH001 on adoption declare and a python raises test, TEST001 wrong symref paths
