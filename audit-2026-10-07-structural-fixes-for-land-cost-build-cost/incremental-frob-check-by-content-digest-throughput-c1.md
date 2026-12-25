+++
id = "01MA66P6TDCTT2W7823PM4ABKW"
title = "Incremental frob check by content digest (throughput c1)"
type = "task"
category = "todo"
priority = "low"
points = 8
parent = "01M4D6NB00MBEV0PRHN15CXZP8"
reporter = "lognd"
created = "2026-12-19T03:49:19Z"
updated = "2026-12-25T14:47:11Z"
labels = ["standalone"]

[[acceptance]]
text = "On a batch, cross-file rules are evaluated again only for the cone of the diff, with the same findings as a full run"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md c1

Why this text is new: Per-file results are already cached by content digest (crates/gob-check/src/filecheck.rs, pipeline.rs 'cached per file digest'). Only the narrowing of cross-file rules to the diff's cone is left, and 'full run stays on CI' is no test. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
