+++
id = "01MAPT9D4XRC0NJZERF36ESK9K"
title = "crunk: `sorry` on the thing, and the rules nobody can switch off"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:42Z"
updated = "2026-12-25T14:40:52Z"
idempotency_key = "open-2026-12-C14"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/**", "crates/crunk-check/**", "crates/crunk/src/status.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT9BY04YM6Q691W3F7RBQJ"

[[acceptance]]
text = "Something with `sorry` that is built, or used by something that is judged, is DRAFT001 and says by what (the outcome of the model is C17 (~A2EVEBQ))"
bound = false

[[acceptance]]
text = "The program has the list of CK8 rule 4 with the WCAG criterion of each; L13 (~7R880N0) refuses `enabled = false` for them"
bound = false

[[acceptance]]
text = "`[[VIEW.accept]]` covers one rule, or with `cause` one kind of gap, at one box, asks for owner, reason and end, and is an Error when nothing needs it any more; `[[VIEW.exempt]]` has the same keys without an end"
bound = false

[[acceptance]]
text = "`crunk status` counts what is open, the oldest first"
bound = false
+++

`sorry = "why"` on a page, view, part or value of an axis takes it out of the rules until something uses it. `phase`, `status`, `content_hash` and `handoff` go.

Words: sorry, accept.

Rules: DRAFT001 EXC001.

Takes away: `crunk handoff ready`, `crunk handoff stamp`, `crunk next` `--ci`, `crunk status` `--dry-run`.

Decided in CK8 (docs/design/shared/open-points-2026-12/01-crunk.md#ck8). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C14.

no-story: the story behind it is the decision page; this ticket builds one part of it.
