+++
id = "01MAG7S4A07TBKTQZ6AWBN4AQ5"
title = "Add the type, layout and token rule family"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-23T01:20:47Z"
updated = "2026-12-23T01:20:47Z"

[[acceptance]]
text = "Given seeded defects for each rule, when crunk check runs, then they fire; thresholds follow section 6.2 (TYPE004 measure range, TOKEN012/013 and COLOR005 meanings from r3)."
bound = false
+++

M2. Depends on W1. Rules: TYPE004-005, TOKEN012-013, FONT001, RESP002, ICON001 (dup of SLOP040), COLOR005. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
