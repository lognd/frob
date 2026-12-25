+++
id = "01MAPTAVG739SVFTTFSJHWJZMZ"
title = "clang-tidy as a shipped tool, with a use after free as its planted mistake"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01M3ZX76WPYZQ4Q5WDQ72AWMZQ"
reporter = "lognd"
created = "2026-12-25T14:40:29Z"
updated = "2026-12-25T14:40:29Z"
idempotency_key = "open-2026-12-R04"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-check/src/tools/**", "docs/guides/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9FBZMJEFT3B9TG9GAAN5"

[[acceptance]]
text = "`tools/clang-tidy.toml` ships; without its compile database it is TOOL001 and says what to run"
bound = false

[[acceptance]]
text = "The planted file holds a use after free, and the check that finds it is named"
bound = false

[[acceptance]]
text = "The page on memory faults names the four answers: `may unsafe at`, clippy, clang-tidy, the sanitizer in the slow lane"
bound = false
+++

Small point 14 of page 03: no memory rules of our own. C and C++ get the known tool, bound like every other one.

Rules: TOOL001.

Decided in D54 (docs/design/shared/open-points-2026-12/03-language.md#d54). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key R04.

no-story: the story behind it is the decision page; this ticket builds one part of it.
