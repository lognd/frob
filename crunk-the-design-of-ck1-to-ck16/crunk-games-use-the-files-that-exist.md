+++
id = "01MAPTB4XRSSWMANF39D8DC773"
title = "crunk: games use the files that exist"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:39Z"
updated = "2026-12-25T14:40:39Z"
idempotency_key = "open-2026-12-C24"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/src/game_files.rs", "crates/crunk-rules/src/gx_files.rs", "crates/crunk-check/src/gx_pack.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT9BAHMXPTZGHV4B70KN13"

[[links]]
kind = "blocked-by"
target = "01MAPTAC1XZD8EC9HXAV12GDGP"

[[acceptance]]
text = "Every row of the table is done and an old key is refused with its new place"
bound = false

[[acceptance]]
text = "Two forms of an element with `glance = true` that are equal in grey are GX022"
bound = false

[[acceptance]]
text = "An event with `needed = true` and one channel, or only a picture, is FEEL001; a switch that does not exist is FEEL002"
bound = false

[[acceptance]]
text = "GX016 follows `seen_from` of the device"
bound = false

[[acceptance]]
text = "`crunk schema` prints the schema of `design/game/*.toml`, and the fixtures fit it"
bound = false
+++

`design/game/hud/*.toml`, `input.toml` and `feedback.toml` are the only home. A key exists only if a rule or a reviewer reads it; the table "Today / Then" of CK14 says where the others go.

Words: glance, needed, give, toggle.

Rules: GX016 GX022 FEEL001 FEEL002.

Decided in CK14 (docs/design/shared/open-points-2026-12/01-crunk.md#ck14). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C24.

no-story: the story behind it is the decision page; this ticket builds one part of it.
