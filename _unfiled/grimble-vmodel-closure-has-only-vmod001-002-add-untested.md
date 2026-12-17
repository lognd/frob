+++
id = "01M9NSTYMBC1444BG5X4HH3XXD"
title = "grimble: vmodel closure has only VMOD001/002; add untested-artifact, orphan-test and trace-cycle rules, and let verified_by name a test on a requirements entity"
type = "story"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-12T18:56:52Z"
updated = "2026-12-17T19:08:31Z"
persona = "a grimble rule author"
capability = "the vmodel closure to report untested artifacts, orphan tests and trace cycles"
outcome_text = "gaps in the requirement to test trace are caught by check"
labels = ["no-criteria"]

[[acceptance]]
text = "Given an artifact with no test, when grimble check runs, then an untested-artifact finding is reported"
bound = false

[[acceptance]]
text = "Given a test tracing to nothing, when grimble check runs, then an orphan-test finding is reported"
bound = false

[[acceptance]]
text = "Given a trace cycle, when grimble check runs, then a trace-cycle finding is reported"
bound = false
+++
