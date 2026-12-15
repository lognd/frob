+++
id = "01M9PTHPVGRNGWDG3SPRPFHRNA"
title = "crunk render on a project with screens but no [[platform]] says 'no (screen,state,platform) cell matches the filters'; new screen scaffolds a screen render cannot use"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T04:28:32Z"
updated = "2026-12-15T15:38:57Z"
labels = ["no-criteria"]
+++

Repro: crunk init; crunk new screen home; crunk render --text -> E-USAGE no cell matches the filters (exit 2), no hint that [[platform]] is missing from crunk.toml or that scenes go in design/scenes. Also crunk new screen home plus a [[screen]] id=home in crunk.toml gives 'E-CONFIG ... [screen[1]].id: duplicate screen id home' that names neither file, and the guides never say screens live in two places (design/screens/*.screen.toml and crunk.toml [[screen]]).
