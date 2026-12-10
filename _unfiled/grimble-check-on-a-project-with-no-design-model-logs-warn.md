+++
id = "01M9GN210KH5GVBXH1HPSE5GZ8"
title = "grimble check on a project with no design model logs WARN root file is not among the supplied files design/model.grmb twice on stderr"
type = "bug"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-10T18:57:08Z"
updated = "2026-12-10T18:57:13Z"
+++

Pilot ts-monorepo: grimble check with a grimble.toml but no design/model.grmb logs the WARN twice on stderr; a project that has no model should be silent (debug level).
