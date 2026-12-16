+++
id = "01M8MMBFJMJ1GHJ4S4H82MHB0Z"
title = "Scenes default to content-box so width:100% plus padding overflows (LAYOUT001)"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T21:46:06Z"
updated = "2026-12-16T15:06:09Z"
labels = ["no-story", "crunk"]

[[acceptance]]
text = "Solver default box-sizing is border-box; explicit content-box still honoured"
bound = true

[[acceptance]]
text = "Browser engine boxes and render apply the same border-box default"
bound = false

[[acceptance]]
text = "Spec and corpus baselines updated"
bound = false
+++

Pilot: 56 LAYOUT001 errors from width:100% with padding because the scene solver defaults to content-box and the scene HTML is judged by authors as with a browser reset. Scenes cannot carry a global reset (style rules are refused), so the default is border-box in solver and the browser engine. (reason no-story)
