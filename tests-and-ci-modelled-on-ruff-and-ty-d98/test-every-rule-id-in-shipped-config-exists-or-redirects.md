+++
id = "01M48NKS4C0ZDYQCADX7WRK7XC"
title = "Test: every rule id in shipped config exists or redirects"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M47QTS14TAZQ67NN2M9NHDJP"
reporter = "lognd"
created = "2026-10-06T13:14:26Z"
updated = "2026-12-25T14:44:21Z"
labels = ["no-story"]
scope = ["crates/gob-config/**", "crates/gob-rules/**", "crates/frob/**"]

[[acceptance]]
text = "An unknown id fails naming file and key"
bound = false
+++

Covers `[rules.ID]` tables and `accept`/`exempt` lines in this repository; user repositories get GRL032.

Why this text is new: Unknown ids in user config are already GRL032; severities and waivers are gone. Decided in D56, FL22 (docs/design/shared/open-points-2026-12/03-language.md#d56; docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
