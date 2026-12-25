+++
id = "01MAPTA22WXCVVB10TWETW1G9M"
title = "Which tests came with a ticket is read from git, and that closes it"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:40:03Z"
updated = "2026-12-25T14:40:03Z"
idempotency_key = "open-2026-12-F39"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-evidence/**", "crates/frob-tests/**", "crates/frob/src/ticket/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9TJD3FFHP05NG3AJ7CTA"

[[links]]
kind = "blocked-by"
target = "01MAPTA1EYSSZTPB35PJNJ6GVN"

[[acceptance]]
text = "The output of `ticket show` in FL29 is a test, line by line"
bound = false

[[acceptance]]
text = "`ticket evidence add K --test NAME --accepts N` needs no run, so `--defer` goes; a name that is neither in the code nor in the newest list is refused with the nearest one, and so is a test that neither came with the ticket nor reaches what it changed (`E-EVIDENCE-UNRELATED`); more than 50 tests for one criterion are refused"
bound = false

[[acceptance]]
text = "A commit that names several tickets is a landing of each, but its tests count only where the mark `frob:ticket K` above a test or a typed line says so"
bound = false

[[acceptance]]
text = "The record names commit, run and tests; the same tests under new names stay"
bound = false

[[acceptance]]
text = "A bug also needs its proof out of the list `before`"
bound = false

[[acceptance]]
text = "Added means that no test had this body before; changed means that the body differs in more than comments and blank lines; another name, file or mark changes nothing"
bound = false

[[acceptance]]
text = "`ticket close K --duplicate-of K2` closes a duplicate: K2 is open or done, what waited for K waits for K2, and a written criterion that K2 does not have in the same words needs a yes"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "`ticket evidence add K --file PATH --accepts N` needs the yes of a listed reviewer; with `--note TEXT` it is material, shows nothing and stays in this clone"
bound = false

[[acceptance]]
text = "`--no-evidence` and evidence by a command are gone, with `allowed_tools`, `report_fields` and the setting `done_requires`; the reasons of the 675 old events become comments"
bound = false

[[acceptance]]
text = "`ticket repair --close-list FILE --ticket K` writes the list as a comment on K and, after the yes to `ticket:K` for exactly this list, closes exactly these; another list is `E-CLOSE-LIST-CHANGED`. It takes only tickets that landed before this change, and goes with the next release (79RCDVV uses it)"
bound = false

[[acceptance]]
text = "`E-DONE-UNMERGED`, `--no-land`, the event `land-exempt`, `ticket closeout` and the setting `waiver_review` are gone; every waiver needs its yes"
bound = false

[[acceptance]]
text = "A criterion without a test is named at once, by `ticket show` and by `frob land K`, not only at the close"
bound = false

[[acceptance]]
text = "The page of `--file` says that a build named in the file must hold the landing of the ticket"
bound = false
+++

A ticket with one criterion or none is met when every test that its own commits brought or changed has passed in a complete full run that holds the landing. With several criteria somebody says which test shows which, and `ticket show` prints the lines. XYNJEZ7 becomes this; the mark `frob:ticket` only sorts the tests of a commit that names several tickets.

Words: evidence add --test.

Takes away: `frob ticket closeout`, `frob ticket close` `--no-changelog` `--no-evidence` `--no-land` `--outcome`, `frob ticket evidence add` `--commit` `--coverage` `--defer` `--fact` `--fresh` `--provider` `--statement`, `[evidence] allowed_tools, report_fields, inline_max_bytes`, `[pm] done_requires`.

Decided in FL29 (docs/design/shared/open-points-2026-12/04-frob.md#fl29). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F39.

no-story: the story behind it is the decision page; this ticket builds one part of it.
