+++
id = "01MAN7794HRRF7THWM2FT77QEN"
title = "Use it on ourselves: release.yml as steps, and the host of the two `curl` lines"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:15Z"
updated = "2026-12-25T14:45:59Z"
idempotency_key = "review-2026-12-N27"
labels = ["no-story"]
scope = ["design/**", ".github/workflows/**"]

[[acceptance]]
text = "`nothing_unchecked_is_published` covers every publishing job"
bound = false

[[acceptance]]
text = 'No line of `design/model.grmb` for a workflow says `net.connect("*")`, except where the step reads the host at run time, and then the reason says from where'
bound = false
+++

Model the jobs of `.github/workflows/release.yml` that check or publish, and the claim its comment makes. The two `curl` lines name their host. The 86 lines for actions go with `8VGYP6H`. See D19, D27 and D62.

Why this text is new: D62 takes the lines for actions out. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
