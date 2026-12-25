+++
id = "01MAPTAF6ZNV9TSJ136TB9KYPH"
title = "crunk: one list for pictures, icons, fonts and sounds"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:16Z"
updated = "2026-12-25T14:40:16Z"
idempotency_key = "open-2026-12-C23"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/**", "crates/crunk-rules/**", "crates/crunk-layout/src/text/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT96VKWFTN754M6AVBJXE0"

[[links]]
kind = "blocked-by"
target = "01MAPT9BY04YM6Q691W3F7RBQJ"

[[acceptance]]
text = "A shipped file without a row, and a row without a file, are ASSET006; files in `[crunk] built` are left out"
bound = false

[[acceptance]]
text = "`licence` is an SPDX name, `own` or `bought`; anything else is SPEC001 with the nearest one. A licence that asks for a credit nobody shows is ASSET005; so is one against commercial use without `permission`"
bound = false

[[acceptance]]
text = "A file that something names and that is not there is ASSET004"
bound = false

[[acceptance]]
text = "A font that is not in the repository is measured with the face of the same widths, and the finding says so"
bound = false

[[acceptance]]
text = "`credit` has the form PAGE.VIEW#BOX, and a box that is not there is SPEC001; a new `permission` needs a yes for `accept:design/assets.toml::FILE:ASSET005`"
bound = false

[[acceptance]]
text = "The files of a row of kind `font` are what the solver measures its `family` with; a test with a font of other widths breaks the line elsewhere"
bound = false

[[acceptance]]
text = "`crunk schema` prints the schema of `design/assets.toml`, and the fixtures fit it"
bound = false

[[acceptance]]
text = "A row for a pattern and one for a file in it: the file's row counts, whatever their order"
bound = false
+++

`design/assets.toml` with one row per file or group. `design/fonts.toml` goes. Liberation Sans and Liberation Mono are bundled beside Liberation Serif.

Words: licence, made_by, credit, permission.

Rules: ASSET004 ASSET005 ASSET006.

Decided in CK13 (docs/design/shared/open-points-2026-12/01-crunk.md#ck13). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C23.

no-story: the story behind it is the decision page; this ticket builds one part of it.
