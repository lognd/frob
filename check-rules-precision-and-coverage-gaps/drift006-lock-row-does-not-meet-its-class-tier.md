+++
id = "01MA5F9DRZ7WHKT0JGXXT3AYNF"
title = "DRIFT006: lock row does not meet its class tier"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-18T21:00:23Z"
updated = "2026-12-23T11:25:35Z"
labels = ["standalone"]

[[acceptance]]
text = "DRIFT006 fires for a row not meeting a configured tier (review without listed reviewer and digest, dual and human always), honours warn_after/error_after, fails closed on unreadable config, never fires with no [drift] tables; rule page, registry, explain, corpus, changelog"
bound = true
+++

Standalone: DL4 landed the tier judge row_meets_tier but nothing calls it; a lock row below its configured [drift.<class>] tier passes frob check
