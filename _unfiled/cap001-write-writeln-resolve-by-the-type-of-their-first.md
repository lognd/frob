+++
id = "01MA4XB1VRE1BVMHM62Y9ZKW2C"
title = "CAP001: write!/writeln! resolve by the type of their first argument, not by name"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-18T15:46:42Z"
updated = "2026-12-23T06:51:00Z"
labels = ["standalone"]

[[acceptance]]
text = "write!/writeln! on a Formatter, String or fmt::Write impl add no fs.write use; on std::fs::File they add fs.write; an unknown receiver stays unresolved; a glob import no longer turns the macro name into a free write call"
bound = false
+++

Standalone: CAP review: gob and crunk fs.write findings were write! sites
