+++
id = "01MAPT8VRJ39X8BVMVRYEFSNYC"
title = "crunk: design values have one home and change along one axis"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:24Z"
updated = "2026-12-25T14:39:24Z"
idempotency_key = "open-2026-12-C01"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-tokens/**", "crates/crunk-spec/**", "crates/crunk-values/**", "crates/crunk-rules/**", "docs/reference/config/crunk.md"]

[[acceptance]]
text = "Every kind of CK5 rule 1 loads; `frame`, `material`, `border`, `transition` are refused and the message names the kind to use"
bound = false

[[acceptance]]
text = "A value with two axes does not load, and the message shows the second name to put in between"
bound = false

[[acceptance]]
text = "The same name in two files is TOKEN002; a name nobody has, or a circle, is TOKEN003; a missing value of an axis is TOKEN006"
bound = false

[[acceptance]]
text = '`because = ".."` beside a value is kept by `fmt` and printed by `crunk tokens`'
bound = false

[[acceptance]]
text = "Contrast is calculated for every combination of the axes a pair depends on; one fixture has two axes and fails only in one of the four combinations"
bound = false

[[acceptance]]
text = "`[palette]` and `[scales]` are refused with the line that takes their place"
bound = false
+++

`design/tokens/*.toml` becomes the only source of colours, sizes and type. A value may depend on one `[axis.NAME]` and then names every value of it. New joined kinds `surface` and `type`. In the same change `[palette]` and `[scales]` go, and the files of this repository are converted.

Words: axis, follows, surface, because.

Rules: TOKEN002 TOKEN003 TOKEN006 CONTRAST001.

Decided in CK5 (docs/design/shared/open-points-2026-12/01-crunk.md#ck5). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C01.

no-story: the story behind it is the decision page; this ticket builds one part of it.
