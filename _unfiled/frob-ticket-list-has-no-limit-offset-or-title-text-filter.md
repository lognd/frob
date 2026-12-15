+++
id = "01M9Q0TW0G10PXAJMP474Y3RQA"
title = "frob ticket list has no --limit, --offset or title/text filter: 4341 tickets return 1.6 MB of JSON, and the same unbounded payload is what the MCP ticket.list tool returns"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T06:18:24Z"
updated = "2026-12-15T15:37:34Z"
labels = ["no-criteria"]

[[acceptance]]
text = "ticket list --limit 20 --json returns 20 rows plus the total; ticket list --search TEXT returns only tickets whose title or body contains TEXT"
bound = false
+++

Repro: 'frob ticket list --json | wc -c' in this repo is about 1.6 MB (4341 rows); --category todo alone is 584 KB. Options are only --category --type --parent --label --blocked --at --all --full --tree --depth; there is no --limit/--offset/--cursor and no --title/--search/--grep, and 'ticket search' does not exist (exit 2). A newcomer or an agent finding an existing ticket before filing a duplicate (the documented workflow) must pull and scan the whole ledger. Add --limit/--offset (envelope reports total) and a --title-contains/--search filter, with a default cap on the MCP verb.
