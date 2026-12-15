+++
id = "01M9P03RKTZKHYT2QVJYWWDBHP"
title = "grimble: Python for, except-as, comprehension and match-capture variables shadowing a module name are flagged as the module"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T20:46:32Z"
updated = "2026-12-15T15:36:49Z"
labels = ["grimble", "redteam", "no-criteria"]

[[acceptance]]
text = "for os in items: os.system(x); except Exception as os; [os.system(x) for os in xs]; case os: os.system(x) are not CAP001 errors"
bound = false

[[acceptance]]
text = "os = os_wrapper() and os = type(..)() local rebinding is not flagged as the os module"
bound = false
+++

Parameters, lambdas and nested defs are already handled (12g); these binders are not. Measured fp17, fp21-23, fp25, p26.
