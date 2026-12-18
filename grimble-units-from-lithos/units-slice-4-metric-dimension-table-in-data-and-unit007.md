+++
id = "01MA302GTR90HTBSVJ6A70Q0VR"
title = "units slice 4: metric dimension table in data and UNIT007 unit-metric-unregistered"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:55:59Z"
updated = "2026-12-18T01:52:27Z"

[[links]]
kind = "blocked-by"
target = "01MA302FRPP5933YJJK8P6DJ1F"

[[acceptance]]
text = "The metric map is data; adding a metric row in a pack fragment needs no Rust change"
bound = false

[[acceptance]]
text = "UNIT007 with rule page and fixture; a wrong-dimension period attr is UNIT002"
bound = false

[[acceptance]]
text = "bound fan_out api <= 1 (bare number) is accepted where the metric is dimensionless and UNIT003 elsewhere; corpus findings otherwise unchanged"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 5, staging step 4. Blocked-by slice 3 (01MA302FRPP5933YJJK8P6DJ1F). Replace the hard-coded metric map (check.rs ~2234, age|latency -> Time, rate -> Rate, size -> Size) with [[metric]] rows in the same TOML (name, dim; rate accepts a registered list of X/time dims: req/s msg/s evt/s op/s B/s %/s). Extend slots: within, retry within, period attrs (time), bound fan_out/writers/units_used (dimensionless). Packs add metrics without Rust. UNIT007 fires for a bound whose metric has no row (today the _ => None fallthrough). Open question 2 in section 6 (any X/time or registered list): default to the registered list.
