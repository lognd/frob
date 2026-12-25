+++
id = "01MAPT93DJVK929RATQVPRDXWY"
title = "`gob.sibling/2`: the one document between the programs"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01M47QSB9W3BVYZ4NPRVX11TG4"
reporter = "lognd"
created = "2026-12-25T14:39:32Z"
updated = "2026-12-25T14:39:32Z"
idempotency_key = "open-2026-12-F31"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-check/src/sibling/**", "crates/gob-check/src/sibling*.rs", "crates/gob-diagnostics/**", "docs/design/shared/sibling-contract.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "The three cases are tests and pass"
bound = false

[[acceptance]]
text = "A sibling is set up when its design file is there; a setting without it is an Error with the line to run"
bound = false

[[acceptance]]
text = "A stored report keeps how each named ticket stood and is used again only if all stand the same"
bound = false

[[acceptance]]
text = "A document that arrived and cannot be read, or an unknown value in it, is SIB001 with the place in the document and the name of the sibling; a program that is stopped by its settings says so in its own words"
bound = false

[[acceptance]]
text = "grimble and crunk write it, frob reads it, and one test holds all three against one description"
bound = false

[[acceptance]]
text = "frob passes `--ticket` and `--base` on, so all three judge the same change"
bound = false

[[acceptance]]
text = "A sibling that is missing, too late or of another version is tried twice and then stands as `not_run=NAME`, never as SIB001; `require_siblings` and the settings for the second try go"
bound = false

[[acceptance]]
text = "Each finding in the document has its severity, also one that is only not judged; the reader refuses one without"
bound = false

[[acceptance]]
text = "The length of the command line does not depend on how many files the ticket has (3,000 paths on Windows)"
bound = false

[[acceptance]]
text = "A sibling that did not run is said once, with what it would have judged"
bound = false

[[acceptance]]
text = "sibling-contract.md section on versions says the same"
bound = false
+++

Closed lists, one commit for all three programs: findings with `value`, `cause` and `suppressed`, the number of places not judged, exceptions, `hints`, `owed`, `duties`, the half of a reviewer's packet, and the views that are drawn and not built. Today three ordinary cases make frob refuse the whole report: a baselined finding, a comment that crunk read, an `exempt` with a rule.

Rules: SIB001.

Takes away: `[check] require_siblings`, `[check] sibling_retry_cap_secs, sibling_retry_factor`.

Decided in FL14 to FL28, small points 11 to 13 (docs/design/shared/open-points-2026-12/04-frob.md#fl14 to #fl28, small points 11). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F31.

no-story: the story behind it is the decision page; this ticket builds one part of it.
