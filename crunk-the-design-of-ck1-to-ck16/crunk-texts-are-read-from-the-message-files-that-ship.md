+++
id = "01MAPT8YABVDQ2BNWC8J9EP0HC"
title = "crunk: texts are read from the message files that ship"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:26Z"
updated = "2026-12-25T14:39:26Z"
idempotency_key = "open-2026-12-C05"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/**", "crates/crunk-ingest/**", "crates/crunk-rules/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8XN4CAJAX1T5XYAM0YXR"

[[acceptance]]
text = "A key in the code that no file has is CONTENT003; so is a place nobody fills"
bound = false

[[acceptance]]
text = "The five ways to write a place (`{x}`, `{{x}}`, `%(x)s`, `%{x}`, `{0}`) have a fixture each"
bound = false

[[acceptance]]
text = "A key defined twice in one language is CONTENT004 with both lines"
bound = false

[[acceptance]]
text = "Without `copy` the rules on texts are off and `crunk status` says so"
bound = false

[[acceptance]]
text = "A text that has other places than the same key in another language is CONTENT003, with both lines"
bound = false
+++

`[crunk] copy`, `source` and `copy_calls` say where the texts are. JSON, `.po` and YAML are read. `design/content/`, the length limits, tone rules and the glossary are not built.

Words: copy, copy_calls, source.

Rules: CONTENT003 CONTENT004.

Decided in CK7 (docs/design/shared/open-points-2026-12/01-crunk.md#ck7). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C05.

no-story: the story behind it is the decision page; this ticket builds one part of it.
