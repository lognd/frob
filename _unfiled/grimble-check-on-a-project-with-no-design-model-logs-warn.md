+++
id = "01M9GN210KH5GVBXH1HPSE5GZ8"
title = "grimble check on a project with no design model logs WARN root file is not among the supplied files design/model.grmb twice on stderr"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-10T18:57:08Z"
updated = "2026-12-23T06:54:10Z"
+++

Pilot ts-monorepo: grimble check with a grimble.toml but no design/model.grmb logs the WARN twice on stderr; a project that has no model should be silent (debug level).
