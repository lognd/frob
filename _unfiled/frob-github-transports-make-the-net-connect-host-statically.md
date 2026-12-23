+++
id = "01MA5VF2HE813NYHFYWF7QZS7A"
title = "frob GitHub transports: make the net.connect host statically visible"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-19T00:33:11Z"
updated = "2026-12-23T07:52:40Z"

[[acceptance]]
text = "the four frob.grmb net.connect accepts (frob-mirror http.rs, run.rs, tick_protect.rs, frob update source.rs) are replaced by per-host grants or removed"
bound = false
+++

the GitHub transports take a finished http::Request, so the host is not statically visible and the net.connect uses are accepted until it is
