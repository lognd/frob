+++
id = "01MB8W99EA682ZTPJK7SX711D0"
title = "Design page headers and the adoption slice table say what the audit found built"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T15:00:55Z"
updated = "2027-01-01T15:00:55Z"
idempotency_key = "hyg-2027-01-01-design-headers"
labels = ["no-story", "standalone"]
scope = ["docs/design/grimble/vmodel-v2.md", "docs/design/grimble/work-truth.md", "docs/design/shared/adoption.md"]

[[acceptance]]
text = "Given the audit of 2027-01-01, when docs/design/grimble/vmodel-v2.md and work-truth.md are read, then each Implementation header says partial and names the built slices with file evidence instead of planned"
bound = false

[[acceptance]]
text = "Given docs/design/shared/adoption.md, when its slice table is read, then AD1 and AD2 show as built, AD3 as partial and AD4 to AD8 carry what is built, with file evidence"
bound = false

[[acceptance]]
text = "Given the changed pages, when cargo dev gen all --check runs, then it passes"
bound = false
+++

## Start here

Read C:/t/audit-open-threads-2027-01-01.md sections (a), (e) and (g), then the three pages named in scope. Mark only what the audit proved built and cite a file for each claim; keep WORK001, WORK002 and DOC003 consistent (the header words stay partial or planned, never implemented while probes are missing). Docs only; run cargo dev gen all --check.

Standalone: docs-only hygiene from the 2027-01-01 open-threads audit; no parent epic owns it
