+++
id = "01MAPT8WDFPRT5T8MX04QSVN62"
title = "crunk: exports of the design values, right in all nested modes"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:24Z"
updated = "2026-12-25T14:39:24Z"
idempotency_key = "open-2026-12-C02"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-tokens/src/export/**", "crates/crunk/src/export.rs", "crates/crunk/tests/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8VRJ39X8BVMVRYEFSNYC"

[[acceptance]]
text = "A browser test sets system setting, attribute and nested attribute in all 14 combinations of CK5 and reads the right colour in each"
bound = false

[[acceptance]]
text = "The Tailwind export holds no colour or size of its own"
bound = false

[[acceptance]]
text = "What a target cannot show is left out and printed in one line per value"
bound = false

[[acceptance]]
text = "The run before landing writes the exported files (FL11); EXPORT001 compares them only where no such run exists"
bound = false

[[acceptance]]
text = "`check --fix` writes all exports that `[crunk.export]` names; `crunk export NAME` writes one, to its path or to `--out PATH`; `crunk tokens` only prints"
bound = false
+++

The CSS export writes `light-dark()` for a light/dark axis and attribute blocks with one media query for every other axis. Tailwind points at the CSS variables. JSON, USS, C#, Figma and DTCG are written from the same table. `[crunk.export]` names one path for each of the seven formats that the code reads. Ticket N87B0DN describes a form that loses the system setting in nested blocks; it closes with this one.

Rules: EXPORT001.

Decided in CK5 (docs/design/shared/open-points-2026-12/01-crunk.md#ck5). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C02.

no-story: the story behind it is the decision page; this ticket builds one part of it.
