+++
id = "01M3AXSD9STSFC2MR8M369JNE8"
title = "STORE call-shape rules in the sysdesign pack"
type = "task"
category = "todo"
priority = "low"
parent = "01M38BCP8YSPMT8SG9Y3VM7F8C"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:42:09Z"
aliases = ["T-6457"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted"]

[[acceptance]]
text = "Each rule has a firing and a clean example, and loads"
bound = false
+++

GRL rules over `Effect`/`function` in `crates/gob-packs/shipped/sysdesign/`, named by family and slug (old number as `was STORE1xx`). Client rows replace the scaffold.

Why this text is new: Rules are GRL over Effect rows in a shipped pack; no Python modules or own client detection; numbers come when the file is written. Decided in D52,D53,D57,D51 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d53, #d57, #d51). The old text stands in the history of this ticket.
