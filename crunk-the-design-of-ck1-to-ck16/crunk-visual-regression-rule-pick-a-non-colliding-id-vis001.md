+++
id = "01M7DQH6RH4YHBRBWD046YF7FZ"
title = "crunk visual regression rule: pick a non-colliding id (VIS001 is grimble-arch) and finish registration + [vis] thresholds"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PV8Y9ANBWJRYDW7YHYY3"
reporter = "lognd"
created = "2026-11-14T19:11:16Z"
updated = "2026-12-23T08:35:05Z"
labels = ["no-story"]
+++

CFF3C0J built crunk_gallery::png_io (commit 654c1ba595 on ticket/CFF3C0J) but VIS001 is owned by grimble-arch. Choose a new id (e.g. VISUAL001), register the rule, md page, [vis] thresholds (crunk-spec scope), bump ids.len(). The png dependency tree also needs an owner vet decision (VET001/3/4, duplicate miniz_oxide) before it can land.
