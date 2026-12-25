+++
id = "01MAPT9JM0B29BYJRQ2FC7Y93F"
title = "One `explain`, and `symbol show`"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-12-25T14:39:47Z"
updated = "2026-12-25T14:39:47Z"
idempotency_key = "open-2026-12-F21"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/*/src/explain_cmd.rs", "crates/grimble/src/why_cmd.rs", "crates/gob-plan/**", "crates/gob-symbols/**", "crates/frob/src/find_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT923V2XA985AHVHQNBX4F"

[[acceptance]]
text = "`explain PLACE --rule ID` shows step by step why a rule fired or not"
bound = false

[[acceptance]]
text = "`explain PLACE --json` gives `answers[]` with kind, rule, verdict, because, place and next_command in all three programs, and ends with 0"
bound = false

[[acceptance]]
text = "`symbol show NAME` prints where it is, who calls it, who tests it and where it is written about; what cannot be decided is `possible`"
bound = false

[[acceptance]]
text = "A word that nothing knows prints the nearest three"
bound = false

[[acceptance]]
text = "What F19 (~533EG33) prints for `explain FINGERPRINT` (the finished line, the file, the place) stays, now in the one form of all answers"
bound = false
+++

`explain` takes a word, a rule, a code, a command, a place, a node or the fingerprint of a finding. `why`, `rule why`, `rule words`, `graph why` and `policy why` go. For code there is `symbol list` and `symbol show`.

Words: explain, symbol show.

Takes away: `frob graph list`, `frob graph why`, `frob rule why`, `frob rule words`, `grimble rule why`, `grimble rule words`, `grimble why`.

Decided in FL23, FL24 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl24). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F21.

no-story: the story behind it is the decision page; this ticket builds one part of it.
