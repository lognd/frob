+++
id = "01M7ETKAPM2000N80NA0W5NAM5"
title = "crunk: layout checks on drawings (safe edge, text size, target size, overflow)"
type = "task"
category = "todo"
priority = "medium"
parent = "01MAG7PV8Y9ANBWJRYDW7YHYY3"
reporter = "lognd"
created = "2026-11-15T05:24:06Z"
updated = "2026-12-25T14:41:45Z"
labels = ["no-story"]

[[acceptance]]
text = "All child tickets are closed, and each of the four rules has a test that fails on a bad drawing"
bound = false
+++

LAYOUT003, LAYOUT004, LAYOUT005 and GX016 judge every drawing in design/drawings/ on every device of design/brief.toml (CK6). The safe edge is [device.NAME] safe. Text size follows seen_from (CK14). Code: crates/crunk-rules, crates/crunk-layout.

Why this text is new: Scenes become drawings and safe edges come from the devices of the brief (CK2, CK6). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
