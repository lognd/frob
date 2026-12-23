+++
id = "01M9NKGM24BKDQC9CJDVG1H2B6"
title = "grimble: no code-checked layering claim; noflow only evaluates declared flows so an undeclared import in the forbidden direction passes"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T17:06:22Z"
updated = "2026-12-23T07:15:01Z"
persona = "the grimble model author"
capability = "declare a layering claim that the code is checked against"
outcome_text = "an undeclared import in a forbidden direction no longer passes"

[[acceptance]]
text = "Given a layering claim and an import in the forbidden direction that no flow declares When grimble check runs Then it reports the import"
bound = false

[[acceptance]]
text = "Given only imports in allowed directions When grimble check runs Then the layering claim reports no finding"
bound = false
+++
