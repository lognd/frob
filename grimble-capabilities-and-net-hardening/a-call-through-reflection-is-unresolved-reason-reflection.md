+++
id = "01M7KFSEEBDGXXR1D6SPTREVQ3"
title = "A call through reflection is Unresolved, reason `reflection`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-17T00:51:24Z"
updated = "2026-12-25T14:47:14Z"
idempotency_key = "10tmk06-bare-invoke"

[[acceptance]]
text = "`MethodInfo.Invoke` and `getattr(x, name)` with a computed name are Unresolved, reason `reflection`, with the line to write"
bound = false

[[acceptance]]
text = "A fixed text as the name is an ordinary call"
bound = false
+++

`MethodInfo.Invoke` on a value nobody can follow. The same for `getattr` with a computed name and for `eval`-like loaders. It names the place and the way out: a `may` with a reason.

Why this text is new: Decided on 25 December 2026. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
