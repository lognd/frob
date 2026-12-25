+++
id = "01MAPT9G15AHEPK3ZAX1PJ77XK"
title = "The ledger never holds a conflict: unsent commands are carried out again"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-25T14:39:44Z"
updated = "2026-12-25T14:39:44Z"
idempotency_key = "open-2026-12-F11"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/gob-git/src/ledger.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[acceptance]]
text = "The case of FL17 (Ada removes a criterion, Ben proves and closes) gives the printed result"
bound = false

[[acceptance]]
text = "A field or state changes only if it still has the value the command saw (`E-FIELD-CHANGED`), a link only if it closes no circle; comments, evidence and list entries always"
bound = false

[[acceptance]]
text = "The fetch of the ledger takes GitHub's branch only when it contains the tip this clone saw last; else it is `E-LEDGER-REWRITTEN` with the command that puts the missing commits back. TICK011 asks whether force pushes are off, for `dev-next` too"
bound = false

[[acceptance]]
text = "What no longer fits is one comment with the command, its time and the code, and one line on the screen"
bound = false

[[acceptance]]
text = "Lists store what was added and removed; two clones that add different labels both keep theirs"
bound = false

[[acceptance]]
text = "1,000 random pairs of offline histories, their clocks up to a day apart, end in the same ledger in both clones, and `ticket doctor` finds nothing new"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "What a command wanted and what stands there already is no event and no comment, only `already=N` in the last line"
bound = false

[[acceptance]]
text = "What `sync` works out itself (closes, reopenings, carried answers) is computed anew and never repeated: two clones that sync at once leave no `not applied` on a ticket"
bound = false

[[acceptance]]
text = "The time in an event's id is the later of two, this computer's own and the newest event on the branch plus a millisecond; `at` keeps when it was typed; a repeated `ticket new` keeps the id of its ticket; the doctor's error about 6 hours goes"
bound = false
+++

git refuses the second push. Then frob takes GitHub's branch as it is and runs this clone's unsent commands on it in their order, each with all its checks. The merge driver and the conflict state go. 70A6DN3 (the same ticket entered twice) is one of these checks.

Rules: TICK011.

Takes away: `frob ledger merge`.

Decided in FL17 (docs/design/shared/open-points-2026-12/04-frob.md#fl17). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F11.

no-story: the story behind it is the decision page; this ticket builds one part of it.
