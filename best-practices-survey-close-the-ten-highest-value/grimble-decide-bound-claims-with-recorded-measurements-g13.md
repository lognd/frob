+++
id = "01M7EXXQ9DWCBRRZJBEBFYVT02"
title = "grimble: decide bound claims with recorded measurements (G13,G14)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2YS9EW765XG9NXNDTXZY7J"
reporter = "lognd"
created = "2026-11-15T06:22:12Z"
updated = "2026-12-25T14:45:10Z"
labels = ["no-story"]

[[links]]
kind = "blocks"
target = "01M96BGW2BG0YA7XXF26YW8PKD"

[[acceptance]]
text = "A recorded measurement yields PROVED or REFUTED"
bound = false

[[acceptance]]
text = "Missing measurement is Unresolved"
bound = false
+++

Research: the notes `frob-research-lifecycle` rec 8. verified_by on a bound claim naming a frob measurer; attrs stimulus and environment; verdict from recorded value ; SYS-LIMIT for size/arity (G14).

Why this text is new: F27 (~614SC7T) (FL27) removes PM020 to PM029, so `as in PM022/PM025` points at rules that go. D12 keeps the kind `measured` for a bound. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
