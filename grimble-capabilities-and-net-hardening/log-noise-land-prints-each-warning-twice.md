+++
id = "01M9NNF4N1D0ZR4ADQP96VE0PY"
title = "Log noise: land prints each warning twice"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T17:40:30Z"
updated = "2026-12-25T14:44:39Z"
+++

land prints each warning twice (Warnings section and warning: lines). Pilot 2026-12g finding 10.

Why this text is new: The gc line is debug since d52d5936ca9 and doctor's probe line is info since 92fb09c5129. PM003 goes with F27 (~614SC7T). The double print is still there (land_view.rs Warnings section and render.rs `warning:`). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
