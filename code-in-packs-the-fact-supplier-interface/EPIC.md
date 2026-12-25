+++
id = "01M6FW57EGYR8Y7XFHERX4A5NZ"
title = "Code in packs: the fact supplier interface"
type = "epic"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-11-03T04:54:53Z"
updated = "2026-12-25T14:47:34Z"
labels = ["milestone:0.534.0"]

[[acceptance]]
text = "A pack with a supplier yields facts that a GRL rule judges, and it cannot open a file or connection"
bound = false
+++

Pack code is a WASM function from one file to facts, never findings, importing nothing. Built with the first pack that needs it; until then PACK006. No effect broker, no download.

Why this text is new: Broker, sandbox effects and external download are replaced by the fact interface. Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). The old text stands in the history of this ticket.
