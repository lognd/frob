+++
id = "01MAHG901705520QX5MK0JM4X3"
title = "Green frob check: exclude frob.reviews data, dismiss_gaps uses ctx audience, fmt"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-23T13:08:29Z"
updated = "2027-01-01T09:36:29Z"
labels = ["standalone"]

[[acceptance]]
text = "frob.reviews data is excluded from the directive scan; ack adopt dismissal reads the audience from the context instead of probing stdio; cargo fmt --all --check passes"
bound = true
+++

Standalone: frob check in CI fails on four PARSE001 findings in a content-addressed review verdict that quotes frob:doc, and on two CAP001 findings from stdio reached through Presence::detect in frob ack adopt dismissals; plus cargo fmt drift
