+++
id = "01M8NH6MBVVSJWWP9GBGS21ZFH"
title = "predictable temp names written with follow-symlink APIs"
type = "bug"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:15Z"
updated = "2026-11-30T07:28:17Z"
+++

explain.rs and tour_cmd.rs write pid-named files in the shared temp dir with fs::write.
