+++
id = "01M4D6NB00MBEV0PRHN15CXZP8"
title = "Performance: fixes from the 2026-10-07 command profile"
type = "epic"
category = "todo"
priority = "high"
parent = "01M4CTDVKQVPSY0SF4XTNT2Q1E"
reporter = "lognd"
created = "2026-10-08T07:29:20Z"
updated = "2026-12-25T14:41:48Z"

[[acceptance]]
text = "In CI `cargo dev profile` shows frob check warm, ticket doctor, status --view work, doctor and land within their budgets"
bound = false
+++

The commands that agents type most must answer quickly. The budgets stand in the profile, and CI measures them (FL13).

Why this text is new: `board` becomes `status --view work`; `cycle velocity` is not in the command list and metrics go. Decided in FL23, FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl27). The old text stands in the history of this ticket.
