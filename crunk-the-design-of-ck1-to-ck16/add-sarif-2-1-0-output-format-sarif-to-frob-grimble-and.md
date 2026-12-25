+++
id = "01M9BTV9YGN82RCRFXPWPYY6HN"
title = "Add SARIF 2.1.0 output (--format sarif) to frob, grimble and crunk check"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-08T22:02:08Z"
updated = "2026-12-23T02:13:28Z"
persona = "a CI integrator"
capability = "frob, grimble and crunk check emit SARIF 2.1.0"
outcome_text = "findings appear in code-scanning tools"

[[acceptance]]
text = "Given a project with findings, when I run check with the sarif format, then it emits valid SARIF 2.1.0 with ruleId, level, 1-based regions and uri locations"
bound = false
+++
