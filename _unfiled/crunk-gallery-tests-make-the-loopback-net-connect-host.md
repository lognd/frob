+++
id = "01MA5VF1Z4D086CM8Y207HDVB1"
title = "crunk gallery tests: make the loopback net.connect host statically visible"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAG7PV8Y9ANBWJRYDW7YHYY3"
reporter = "lognd"
created = "2026-12-19T00:33:10Z"
updated = "2026-12-23T08:33:57Z"

[[acceptance]]
text = "the accepts on crates/crunk-gallery/tests/it/triage.rs::http and crates/crunk/tests/it/gallery.rs::http are replaced by a host grant or removed"
bound = false
+++

the crunk gallery tests connect to a loopback port picked at runtime, so a host grant cannot be satisfied; the uses are accepted until the triage helper exposes a static host
