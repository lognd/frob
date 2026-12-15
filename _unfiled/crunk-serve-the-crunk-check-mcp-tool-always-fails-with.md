+++
id = "01M9NMGBZ5P1QAF803MGXF50YB"
title = "crunk serve: the crunk_check MCP tool always fails with unexpected argument '--skip-tools'"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-12-12T17:23:39Z"
updated = "2026-12-15T15:34:47Z"
labels = ["no-criteria"]
+++

Pilot 12g. Over 'crunk serve' (MCP stdio) the crunk_check tool returns E-USAGE: unexpected argument '--skip-tools' found, remedy 'usage: crunk check --json', with or without the only argument. query and outline tools work. An agent cannot run check through MCP at all.
