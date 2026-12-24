+++
id = "01M9NKG5TNHV5VEX858FDKYKRP"
title = "grimble: net.connect with a literal host outside the grant (fetch of evil prefix + var) is only unresolved and the gate passes under trusted nodes"
type = "bug"
category = "in-progress"
priority = "high"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T17:06:03Z"
updated = "2026-12-24T19:39:42Z"
scope = ["crates/grimble-bind"]

[[acceptance]]
text = "A literal net.connect host that no granted host extends is a CAP001 error even with a dynamic tail (test: cargo test -p grimble-bind --test it caps)"
bound = false
+++
