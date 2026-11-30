+++
id = "01M8NH6KVT0QEB6AA2J2QE5WBW"
title = "frob trust --tools swallows an invalid frob.toml and accepts an empty root commit"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:15Z"
updated = "2026-11-30T10:05:36Z"

[[acceptance]]
text = "An unparseable frob.toml is an error from the work-tree stage readers, not an empty stage list"
bound = true

[[acceptance]]
text = "An empty root commit is refused before a tool trust grant"
bound = true
+++

CheckTable::load errors become defaults; root_commit returns empty on git failure and the grant is keyed to it.
