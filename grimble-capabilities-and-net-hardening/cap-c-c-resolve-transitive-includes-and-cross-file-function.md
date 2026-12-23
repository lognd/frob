+++
id = "01M681KDWBJTWWABCMN6N5SBDV"
title = "CAP C/C++: resolve transitive includes and cross-file function pointers"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-31T03:56:06Z"
updated = "2026-12-23T07:54:48Z"
labels = ["no-story"]
scope = ["crates/gob-symbols/src/c_uses.rs"]

[[acceptance]]
text = "Names supplied by transitive includes resolve beyond maybe; implicit declarations and cross-file function pointers are reported Unresolved or resolved, never silent."
bound = false
+++

Transitive includes and implicit declarations give maybe only, and cross-file function pointers are not seen. (found while working ~S1VG0FG)
