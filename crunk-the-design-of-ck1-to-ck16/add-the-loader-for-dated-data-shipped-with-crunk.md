+++
id = "01MAG7RGB30SV4AJ5F8WE914SW"
title = "Add the loader for dated data shipped with crunk"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PFHP65E2X5GP4C6BX3FY"
reporter = "lognd"
created = "2026-12-23T01:20:27Z"
updated = "2026-12-25T14:48:15Z"

[[acceptance]]
text = "A finding based on data past its limit names the month and year, and the run does not fail because of the age"
bound = false
+++

CK16.3: data that ages (browser support and the like) ships in the program with its source, date and age limit. Old data never fails a check; a finding that uses it says `as of <month year>`. File: crates/crunk-spec (now holds the SLOP060 loader in tells.rs, which goes with the SLOP rules).

Why this text is new: CK16.3 sets how old data behaves, and the SLOP060 word list goes with the SLOP family (CK9.1). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
