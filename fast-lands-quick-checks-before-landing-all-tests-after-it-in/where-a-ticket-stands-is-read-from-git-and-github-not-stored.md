+++
id = "01MAPT8YYSBKG4C82DPSVKN680"
title = "Where a ticket stands is read from git and GitHub, not stored"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T14:39:27Z"
updated = "2026-12-25T14:39:27Z"
idempotency_key = "open-2026-12-F04"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/frob-land/**", "crates/frob-evidence/src/commit/**", "crates/frob/src/ticket/**"]

[[links]]
kind = "blocked-by"
target = "01MA66P7P10ZVZVHKD7TTT7E5Z"

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[acceptance]]
text = "The table of FL15 (seven moments of ticket K7Q2HM4 and what D4H9SVM may do) is a test"
bound = false

[[acceptance]]
text = "A commit names its ticket in the first line or in `Frob-Ticket:`; `This reverts commit <OID>` takes that commit away when the change is its exact reverse, and a revert of the revert gives it back; a commit of a try that names no ticket, or only another one, stops the quick checks. `chore: generated files` needs no ticket and may hold only files inside `writes` and lowered numbers of the baseline"
bound = false

[[acceptance]]
text = "The lander picks with `-x`, moves `dev-next` and deletes the tries of the batch with one `push --atomic`, each only while it stands at the checked commit"
bound = false

[[acceptance]]
text = "A mark counts only when the run it names is ours, was started as FL15 says and holds this commit; for `release cut` alone also a run that a push to `release/X.Y` started, when each commit there that touches `.github/` is a copy, stands in the last tag or has its yes"
bound = false

[[acceptance]]
text = "When GitHub cannot be read nothing closes, and the view says how old it is"
bound = false

[[acceptance]]
text = "The batch leaves empty commits out. Commits below a claim made with `--here` count for its ticket: the lander writes `Frob-Ticket:` into them and `Closes: #412` into the last one"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "A blocker is met when it is done, when it is accounted for (each criterion has a test that passed, a yes, or the name it waits for) and has landed, or when it is accounted for and its try is green, which only one may be. A dropped one goes on blocking, a duplicate hands over to the ticket it names; after a revert it blocks again whoever has not started"
bound = false

[[acceptance]]
text = "The conversion turns wont-fix and invalid into `dropped` with their reason, and writes the 2,386 landings that lie on `dev-next` into their tickets as `landed_before`, which counts like a commit that names the ticket; a list `TICKET = COMMIT` that somebody typed (7TED887 and others whose commit names no ticket) is read with them"
bound = false

[[acceptance]]
text = "An epic with an open ticket below it cannot be dropped; one closes when all below it are closed and at least one is done, and its own criteria are shown then. `ticket reopen` leads to `todo`"
bound = false

[[acceptance]]
text = "`in-review`, the field `outcome`, `queued`, the event `land`, `blocks-lands`, `train-red`, `train-evicted`, `require_base_green`, `--override-base-ci` and `block_on_unknown_ci` are gone"
bound = false

[[acceptance]]
text = "Whether a drop or a duplicate needs a yes follows the strictest type the ticket has had since `triage`"
bound = false

[[acceptance]]
text = "The labels `milestone:X` become the field, `area:` and `component:` go in the conversion"
bound = false

[[acceptance]]
text = "`frob ticket url` is gone: `ticket show` prints the address"
bound = false
+++

One word out of six is stored: `triage`, `todo`, `in-progress`, and for the end `done`, `dropped` or `duplicate`. "Landed as", "waits for tests" and "reverted by" are computed from the commits of the fetched `dev-next` and the marks on them, by one function that lists, board, close and `ticket show` ask.

Words: Frob-Ticket.

Takes away: `frob ticket url`.

Decided in FL15 (docs/design/shared/open-points-2026-12/04-frob.md#fl15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F04.

no-story: the story behind it is the decision page; this ticket builds one part of it.
