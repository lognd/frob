+++
id = "01MAPT99DQS53BMJ8HFWWVA11M"
title = "Numbers of new rules come from a command, not from a ticket"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:38Z"
updated = "2026-12-25T14:39:38Z"
idempotency_key = "open-2026-12-L05"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-dev/src/new_rule.rs", "CONTRIBUTING.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "Two branches that take the same number do not merge, because both write the same file name"
bound = false

[[acceptance]]
text = "A number that was used once and is gone is not given again; the list of gone ids is read (B7EJ1YK)"
bound = false

[[acceptance]]
text = "No open ticket has a rule number in its title that the program does not know"
bound = false
+++

`cargo dev new-rule STORE redis-set-without-ttl`, and `grimble rule new` for a rule file, take the highest number the family ever had plus one and write the files. 67 open tickets carry invented numbers; their titles get family and slug, and the old number stays in the text as `was STORE103`.

Words: new-rule.

Decided in D51 (docs/design/shared/open-points-2026-12/03-language.md#d51). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L05.

no-story: the story behind it is the decision page; this ticket builds one part of it.
