+++
id = "01MAPTAKYB97TF4HJ6XVAGHTAV"
title = "`status --view quality`: which tickets broke the full run, and which a bug names as its cause"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M48Q294B33TB7C0GSATZRGJB"
reporter = "lognd"
created = "2026-12-25T14:40:21Z"
updated = "2026-12-25T14:40:21Z"
idempotency_key = "open-2026-12-F30"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-metrics/**", "crates/frob/src/**"]

[[links]]
kind = "blocked-by"
target = "01MANH3B9WRKY7XYEA1ZWS7PY0"

[[links]]
kind = "blocked-by"
target = "01MAPTA1EYSSZTPB35PJNJ6GVN"

[[acceptance]]
text = "A week is final 30 days after its last landing, and the view says until when it is not"
bound = false

[[acceptance]]
text = "Below 100 tickets no percent is printed"
bound = false

[[acceptance]]
text = "A red run without a found cause stands apart and counts for nobody; the number of bugs with `--caused-by unknown` stands beside the others; a bug that frob opened for a red run counts only in the first column"
bound = false

[[acceptance]]
text = "The table of FL28 is a test; a commit given as cause is turned into its ticket"
bound = false

[[acceptance]]
text = "One line says how many tickets closed on a test, on their landing, on a yes and on a waiver"
bound = false

[[acceptance]]
text = "PM052, PM053, `ticket doctor --evidence` and the settings `max_landed_share`, `max_waived_share` and `share_window` are gone: a landing is enough only for what needs no test (FL29), and every waiver has its yes"
bound = false
+++

Counts and no rating. GEP7VM1 becomes this, and `ticket doctor --evidence` (ZF83N2B) moves here.

Words: --view quality.

Decided in FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl28). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F30.

no-story: the story behind it is the decision page; this ticket builds one part of it.
