+++
id = "01M8NH60JBERPBBR7YD0WK0V19"
title = "crunk: rule loaders cap and refuse non-regular files, review walk no longer follows links"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:09:55Z"
updated = "2026-11-30T10:05:36Z"
scope = ["crates/crunk*/**"]

[[acceptance]]
text = "Crunk rule loaders read only regular files and refuse a file over the size cap"
bound = true

[[acceptance]]
text = "The review digest marks an unreadable file with a marker rather than digesting it as empty"
bound = true
+++
