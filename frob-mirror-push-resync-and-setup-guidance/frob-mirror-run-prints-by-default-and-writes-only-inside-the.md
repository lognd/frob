+++
id = "01M3ZX845P69N8FQXVAD08W4A6"
title = "`frob mirror run` prints by default and writes only inside the workflow"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01M6FW58SKZYQ8GM8WMDEPMD5N"
reporter = "lognd"
created = "2026-10-03T03:34:43Z"
updated = "2026-12-25T14:49:00Z"
idempotency_key = "m2-mirror-push-verb"
labels = ["milestone:2", "area:mirror", "no-story"]
scope = ["crates/frob/src/mirror_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01M4052VPY02N0B9G461J6PKS1"

[[links]]
kind = "blocked-by"
target = "01MAPTAJ20Z4M7F8BD9HEETH8G"

[[acceptance]]
text = "On a computer it prints what it would write and writes nothing"
bound = false

[[acceptance]]
text = "In the workflow it writes, and `--resync` compares every ticket"
bound = false
+++

See FL18. Needs F14 (~HEETH8G).

Why this text is new: Decided on 25 December 2026. Decided in FL18 (docs/design/shared/open-points-2026-12/04-frob.md#fl18). The old text stands in the history of this ticket.
