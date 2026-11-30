+++
id = "01M8NH6KVT0QEB6AA2J2QE5WBW"
title = "frob trust --tools swallows an invalid frob.toml and accepts an empty root commit"
type = "bug"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:15Z"
updated = "2026-11-30T10:00:53Z"

[[acceptance]]
text = "An unparseable frob.toml is an error from the work-tree stage readers, not an empty stage list"
bound = false

[[acceptance]]
text = "An empty root commit is refused before a tool trust grant"
bound = false
+++

CheckTable::load errors become defaults; root_commit returns empty on git failure and the grant is keyed to it.
