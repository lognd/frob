+++
id = "01M9R5HCAYW2WV7VCWRFKJTK25"
title = "frob/grimble/crunk own config files (crunk.toml, grimble.toml, package.json) are reported as 'opaque text files, no adapter' by AFFECT001 after init"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:50Z"
updated = "2026-12-15T15:34:41Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. After frob init, grimble init and crunk init, frob check reports 'unresolved AFFECT001: 7 opaque text file(s) (no adapter, first crunk.toml) were not examined by 22 rules'. The files frob's own tools scaffold are the first examples. Expected: toml/json config files either get a no-op adapter or are excluded from AFFECT001's count, so a fresh project does not start with an unresolved the tools themselves created.
