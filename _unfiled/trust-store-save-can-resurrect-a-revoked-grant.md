+++
id = "01M8NH6JXN1Z5YJX43HGVHDHM7"
title = "trust store save can resurrect a revoked grant"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:14Z"
updated = "2026-11-30T10:15:32Z"

[[acceptance]]
text = "A stale store handle cannot resurrect a grant another handle revoked"
bound = true
+++

gob-trust store open..save is an unlocked read-modify-write; a concurrent revoke can be undone by an older in-memory copy saved later.
