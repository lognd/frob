+++
id = "01M681KDPZD7KFQDRP9ETB5KXR"
title = "CAP C++: flag member calls, std::function members and field_expression; handle in-class shadowing"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-31T03:56:06Z"
updated = "2026-12-23T07:54:19Z"
labels = ["no-story"]
scope = ["crates/gob-symbols/src/c_uses.rs"]

[[acceptance]]
text = "Method calls and std::function member calls are reported Unresolved; field_expression callees are flagged in C++; in-class member names shadow libc names."
bound = false
+++

C++ method and std::function member calls are not flagged, in-class member shadowing is ignored, and field_expression is not flagged in C++. (found while working ~S1VG0FG)
