+++
id = "01M8MRTDGQ0B11WWQ45XJB9SY4"
title = "grimble: guard rules can be switched off in [rules], and weakened_by_config omits off rules, long accept horizons and the gate-failure text header"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T23:04:09Z"
updated = "2026-11-30T09:57:13Z"
labels = ["no-story"]

[[acceptance]]
text = "Given [rules.<guard id>] severity=off, when config loads, then it is refused; given any other rule off or accept_max_days above 90, then weakened_by_config lists it and text mode prints it even when the gate fails."
bound = true
+++

[rules.MDL008] severity=off was accepted; weakened_by_config missed off rules and accept_max_days above default; text mode dropped warnings on a failed gate. No story: grimble re-audit finding fix.
