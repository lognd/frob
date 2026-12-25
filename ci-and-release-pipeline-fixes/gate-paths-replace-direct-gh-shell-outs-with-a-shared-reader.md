+++
id = "01M7EXR1KCB0F9WCR151BCDYP3"
title = "gate paths: replace direct gh shell-outs with a shared reader"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-11-15T06:19:06Z"
updated = "2026-12-25T14:41:51Z"
labels = ["no-story"]

[[acceptance]]
text = "No code outside the wrapper starts `gh`"
bound = false
+++

Source: frob-audit2-repo.md M5. Evidence: base_ci.rs:86,114, release_cmd.rs:461, import_crunk.rs:89 call gh. Related ~9X8NB5R, ~MY5FAWE. Remedy: one CiReader/gh wrapper. Files: those.

Why this text is new: 'No direct Command::new("gh") outside the wrapper' is met already, because the calls go through Program::Tool { name: "gh" } (base_ci.rs, release_cmd.rs, import_crunk.rs). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
