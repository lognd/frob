+++
id = "01M3ZX85DAD1HTEWWBMSB05K03"
title = "Print the setup for the mirror, including the GitHub autolink"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M6FW58SKZYQ8GM8WMDEPMD5N"
reporter = "lognd"
created = "2026-10-03T03:34:44Z"
updated = "2026-12-25T14:47:38Z"
idempotency_key = "m2-mirror-init"
labels = ["milestone:2", "area:mirror", "no-story"]
scope = ["crates/frob/src/mirror_cmd.rs"]

[[acceptance]]
text = "The steps are printed, no keyring is named, the autolink format is verified or called unsupported"
bound = false
+++

Print App, permissions, restricted environment with the App key only, workflow, [mirror] bot_ids and autolink; write nothing.

Why this text is new: No marker keyring and no other target; bot_ids names the app. Decided in FL18 (docs/design/shared/open-points-2026-12/04-frob.md#fl18). The old text stands in the history of this ticket.
