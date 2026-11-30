+++
id = "01M8NH606DQEE8GVVA3MV0N6SJ"
title = "crunk: GALLERY003 fails closed on an unparseable expires_at"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:09:55Z"
updated = "2026-11-30T10:15:34Z"
scope = ["crates/crunk*/**"]

[[acceptance]]
text = "An unparseable expires_at is a GALLERY003 finding, not a permanent approval"
bound = true
+++
