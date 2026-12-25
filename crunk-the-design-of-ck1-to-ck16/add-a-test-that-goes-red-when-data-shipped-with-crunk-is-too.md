+++
id = "01MAG7T88DX0EFZNFG3TEARA6H"
title = "Add a test that goes red when data shipped with crunk is too old"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAG7PWHJ7D7FMRXZRA0VA48Z"
reporter = "lognd"
created = "2026-12-23T01:21:24Z"
updated = "2026-12-25T14:41:08Z"

[[acceptance]]
text = "Given an expired data file, when crunk doctor runs in release CI, then the release fails."
bound = false
+++

M6. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
