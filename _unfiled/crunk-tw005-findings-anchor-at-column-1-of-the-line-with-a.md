+++
id = "01M9NAYM51GK4R749VTHYDQ1YD"
title = "crunk TW005 findings anchor at column 1 of the line with a zero width range"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T14:36:43Z"
updated = "2026-12-15T15:34:55Z"
persona = "a developer running crunk check on a Tailwind project"
capability = "see a TW005 finding point at the offending class token"
outcome_text = "the editor underlines exactly the default-scale class, even in a multi-line className"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a multi-line className with p-4 on a later line, When crunk check runs, Then the TW005 finding span covers exactly p-4"
bound = false
+++
