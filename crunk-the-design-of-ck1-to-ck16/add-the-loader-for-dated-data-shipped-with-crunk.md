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
updated = "2026-12-25T14:41:08Z"

[[acceptance]]
text = "Given a data file with retrieved/source/schema/expires/sha256, when it is expired, then dependent rules downgrade to advisory and doctor reports it; SLOP060.toml is migrated as first consumer."
bound = false
+++

M1. Depends on W1. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
