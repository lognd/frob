+++
id = "01MAPT9SZ35TS2NWW05GJKTPRV"
title = "`release cut`: each call does the next step, and only a green run gets the tag"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-25T14:39:55Z"
updated = "2026-12-25T14:39:55Z"
idempotency_key = "open-2026-12-F01"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-release/**", ".github/workflows/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8YYSBKG4C82DPSVKN680"

[[links]]
kind = "blocked-by"
target = "01MAPT923V2XA985AHVHQNBX4F"

[[links]]
kind = "blocked-by"
target = "01MAPT9854EX9T5ZMZDRTR9H3Q"

[[links]]
kind = "blocked-by"
target = "01MAPT9QCJ67RNQK5BFQT44EGV"

[[links]]
kind = "blocked-by"
target = "01MAPT9SAG0JTP30VANRGEMTAR"

[[acceptance]]
text = "Two agents who type the same `release cut` start nothing twice"
bound = false

[[acceptance]]
text = 'It takes the newest commit marked "all tests" that holds every landed ticket of the milestone, without an error, without an open ticket that frob opened for a full run, for the slow lane or for a no to a picture or text (`opened_by`), with every epic of the milestone closed, with fragments that compile and with nothing owed; otherwise it says which of these is missing. A commit that starts no full run keeps the mark of the one below it'
bound = false

[[acceptance]]
text = "Every full run also runs `check --release` and uploads what only a release asks for as a list of its own; it turns nothing red; `release status` prints it on any day, and `release cut` refuses with `owed` before a machine starts"
bound = false

[[acceptance]]
text = "Whenever the newest tag is not inside `release/X.Y`, a call first takes it in with `git merge -s ours <tag>`, so that `main` can follow every time, also when a patch came out meanwhile; the branch moves only forward and only through this command"
bound = false

[[acceptance]]
text = "After a red run the number is still free: the repair lands on `dev-next` with the label `release:X.Y.Z`, and the next call copies it and compiles the changelog again. A copy that does not apply opens a linked ticket K2 for the old line and prints `frob work K2 --from release/X.Y`; its commit takes the place of the copy"
bound = false

[[acceptance]]
text = "Without a green run there is no tag: `E-CUT-NOT-READY` with ci-pending, ci-red, ci-unknown, conflict, owed or open; `--override` cuts although one ticket is open and never skips this run"
bound = false

[[acceptance]]
text = "The tag carries the sum of `release.json`; the command starts `release.yml` as it stands on `dev-next`, and a tag made by hand starts nothing"
bound = false

[[acceptance]]
text = "The yes for `--override K` is one for `release:VERSION:K`; one for `ticket:K` does not count"
bound = false

[[acceptance]]
text = "Owed is every line of `check --release`; `planned` and `sorry` count inside the scope of this version (`[vmodel.release.milestones]`), without such a line the whole model. An epic of this version whose goal lies outside, and a goal inside whose epic belongs to another version, are named with the line to write"
bound = false

[[acceptance]]
text = "The answers to `page:`, `law:` and `release:` are read from the ledger"
bound = false

[[acceptance]]
text = "`--wait 9m` keeps the call open until there is something to do, at most that long"
bound = false

[[acceptance]]
text = "Where work lands on `main` the command makes no branch: it starts the workflow in `[ci] build` by hand on the chosen commit and sets the tag when that is green; only a patch makes a branch, from the last tag. Without a ledger it asks for no tickets and no epics"
bound = false

[[acceptance]]
text = "When a machine failed and not the code, the same call starts the failed jobs once more and names them; red a second time is `broken` with the address"
bound = false

[[acceptance]]
text = "`release cut` for a patch prints the commands with which the owner withdraws the broken version from crates.io and PyPI; it runs none of them"
bound = false
+++

A commit on `release/X.Y` gets the run of F43 (~QT44EGV). Only a green run gets the tag. The command keeps no state: each call looks at branch, run and tags and does the next step.

Words: release cut, candidate, release.json.

Takes away: `frob release cut` `--push`, `[release] require_ci`.

Decided in FL14 (docs/design/shared/open-points-2026-12/04-frob.md#fl14). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F01.

no-story: the story behind it is the decision page; this ticket builds one part of it.
