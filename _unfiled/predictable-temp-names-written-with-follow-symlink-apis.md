+++
id = "01M8NH6MBVVSJWWP9GBGS21ZFH"
title = "predictable temp names written with follow-symlink APIs"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:15Z"
updated = "2026-11-30T10:15:32Z"

[[acceptance]]
text = "Run report directories are created exclusively with private names, and a pager page is staged by atomic rename so a planted symlink is replaced, never followed"
bound = true
+++

explain.rs and tour_cmd.rs write pid-named files in the shared temp dir with fs::write.
