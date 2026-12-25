+++
id = "01MAPTAEK6ZRJZE27S0AC37SN4"
title = "crunk: the new rules on accessibility that read files"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:16Z"
updated = "2026-12-25T14:40:59Z"
idempotency_key = "open-2026-12-C18"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-rules/**", "packs/crunk-web/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8YABVDQ2BNWC8J9EP0HC"

[[links]]
kind = "blocked-by"
target = "01MAPT9DVE0SJ39F0A00NJDCMP"

[[acceptance]]
text = "Each rule has a page, a fixture that fires, one that stays silent, and one for each exemption of its row"
bound = false

[[acceptance]]
text = "A rule that rests on a likeness, a shape or a number nobody here chose is judged as in D54 (L21 (~1XEQP1F)) or ships as a hint"
bound = false

[[acceptance]]
text = 'A11Y142 is Unresolved, never an Error: a `video` that is not `muted`, has no `<track kind="captions">` and whose row in `design/assets.toml` has no `captions`'
bound = false
+++

The rows A11Y120 to A11Y127 and A11Y140 to A11Y142 of 02-crunk-rules.md, section 2. Where the need is `files, running`, this is the half that reads files. Each rests on a public standard, and its page names it.

Rules: A11Y120 A11Y121 A11Y122 A11Y123 A11Y124 A11Y125 A11Y126 A11Y127 A11Y140 A11Y141 A11Y142.

Decided in CK9 (docs/design/shared/open-points-2026-12/01-crunk.md#ck9). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C18.

no-story: the story behind it is the decision page; this ticket builds one part of it.
