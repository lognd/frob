+++
id = "01MAPT9KWY0T1SS9T2S79JRKBW"
title = "`ticket import FILE`: many changes at once, all or nothing"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-25T14:39:48Z"
updated = "2026-12-25T14:39:48Z"
idempotency_key = "open-2026-12-F24"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/frob/src/ticket/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[acceptance]]
text = "One wrong line and nothing is written; the message has its number"
bound = false

[[acceptance]]
text = "The same file again changes nothing and says `already=N`; a known alias (`shop:12`) with another text is refused, so another project can keep one growing file"
bound = false

[[acceptance]]
text = "300 lines are one commit and take under 10 seconds"
bound = false

[[acceptance]]
text = "`new`, `update` and `comment` ask the same function about home folders (TICK004), addresses and secrets"
bound = false

[[acceptance]]
text = "`ticket import --from shop FILE` is for another project's reports: only new ones are read, line by line, into `triage`; a parent, a link, a label or a priority in it is refused by name; a line that changed is named and skipped"
bound = false

[[acceptance]]
text = "The number of FL17 goes up only if the events change"
bound = false

[[acceptance]]
text = "A sum over each line says which one changed since the last import; `ticket update K --add-alias shop:12` ties an old ticket to a line, and an alias belongs to one ticket"
bound = false

[[acceptance]]
text = "`frob check --format sarif` prints the findings for GitHub's own view; nothing reads it back"
bound = false
+++

JSON lines with new, update, link, unlink and comment, from a file or standard input. `@name` is a ticket made earlier in the file. The ledger is public, so a text with a home folder, an e-mail address or something like a secret is refused, and the cleaned line is printed.

Words: ticket import.

Rules: TICK004.

Takes away: `frob mirror alias`, `frob ticket update` `--add-new-scope` `--class` `--from` `--wait`.

Decided in FL24 (docs/design/shared/open-points-2026-12/04-frob.md#fl24). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F24.

no-story: the story behind it is the decision page; this ticket builds one part of it.
