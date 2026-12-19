+++
id = "01MA546EEC2WNJP572DX5JAHSV"
title = "vmodel slice 6b: narrow via-children, off by default, flip list in status --view vmodel"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T17:46:31Z"
updated = "2026-12-19T01:08:03Z"
labels = ["standalone"]

[[acceptance]]
text = "[vmodel] narrow_via_children (default off) makes only requirements-level owners take their children's state; status --view vmodel lists every row that would flip while off; a spec artifact with verified children and no own evidence is missing and VMOD004 when on"
bound = true
+++

Standalone: vmodel slice 6b of evidence-strength.md 10: spec artifacts must not silently take their children's state
