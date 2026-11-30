+++
id = "01M8MMBFXP04QWEKR3JGBQGHRY"
title = "SCENE001 and SCENE003 do not say what is allowed; empty data-copy element solves to zero size silently"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T21:46:06Z"
updated = "2026-11-30T06:31:02Z"
labels = ["no-story", "crunk"]

[[acceptance]]
text = "SCENE001 message names the nearest supported property or the allowed set"
bound = true

[[acceptance]]
text = "SCENE003 message lists allowed tags and the nearest alternative"
bound = true

[[acceptance]]
text = "box-shadow and colour background accepted"
bound = true

[[acceptance]]
text = "SCENE006 flags empty data-copy elements"
bound = true
+++

Pilot: background, box-shadow, select, table rejected with no list of the allowed set or the nearest alternative. box-shadow and a colour-only background are paint-only and now accepted; messages name the alternative; a new SCENE006 flags a data-copy element with no text. (reason no-story)
