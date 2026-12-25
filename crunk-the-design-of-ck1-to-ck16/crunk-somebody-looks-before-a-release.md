+++
id = "01MAPTB30MZZZCE1PWA2NJJ9RN"
title = "crunk: somebody looks before a release"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:37Z"
updated = "2026-12-25T14:40:37Z"
idempotency_key = "open-2026-12-C21"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-check/src/review.rs", "crates/crunk/src/review.rs", "crates/crunk-gallery/src/triage/**", "crates/crunk-spec/**", "crates/gob-lock/**", "crates/frob/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9D4XRC0NJZERF36ESK9K"

[[links]]
kind = "blocked-by"
target = "01MAPT9SAG0JTP30VANRGEMTAR"

[[links]]
kind = "blocked-by"
target = "01MAPTAWTJK22AV4FEWVAJA1F5"

[[acceptance]]
text = "One cause is one packet and one answer: a changed token with nine views asks once"
bound = false

[[acceptance]]
text = "Equal pictures, or another machine with equal facts, ask nobody; a look at a drawing carries over when the comparison finds nothing"
bound = false

[[acceptance]]
text = "A wrong answer about the sign refuses the file; `cannot_tell` names one of three ways out"
bound = false

[[acceptance]]
text = "An answer to one question stays good while the picture in that place stays the same"
bound = false

[[acceptance]]
text = "`crunk approve` and `crunk reject` write a file into `NAME.reviews/` only where frob is not used, and name the frob command elsewhere; there `--shots DIR` names the downloaded shots and `--add FILE` takes grimble's half"
bound = false

[[acceptance]]
text = "`crunk review`, `ack`, the triage page, HUMAN001 and HUMAN002 go"
bound = false

[[acceptance]]
text = "A view that lost a `must` line, `serious` or `satisfies` is asked for again, and the packet prints the line"
bound = false

[[acceptance]]
text = "The question `player` has the subject `game` and comes back only when `design/game/**` or the devices changed"
bound = false

[[acceptance]]
text = "A no opens one repair ticket"
bound = false
+++

LOOK001 asks for a look at every built view whose picture or text changed. The packet holds pictures, facts, the brief, the views around it and at most eight of the 13 questions. The answer, yes or no, is an event in the ledger, because the change has landed (FL21); without frob it is a file.

Words: look, sign, fine, change, cannot_tell.

Rules: LOOK001.

Takes away: `crunk approve` `--all` `--non-interactive` `--reject`.

Decided in CK9, CK10 (docs/design/shared/open-points-2026-12/01-crunk.md#ck9, #ck10). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C21.

no-story: the story behind it is the decision page; this ticket builds one part of it.
