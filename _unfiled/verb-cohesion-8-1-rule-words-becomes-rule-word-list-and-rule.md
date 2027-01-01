+++
id = "01MB8XKBNYP2J88TFE0ZXK1HVQ"
title = "verb cohesion 8.1: rule words becomes rule word list and rule word show WORD"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T15:23:53Z"
updated = "2027-01-01T15:23:53Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given frob or grimble, When I run rule word list then rule word show WORD, Then the catalog lists and one entry shows, and the old rule words exits 2 with a remedy showing the new command"
bound = false
+++

## Start here
Files: crates/gob-product/src/rule_cmd.rs (RuleWords), crates/frob/src/product.rs, crates/grimble/src/lib.rs, crates/frob/tests/it/shared_verbs.rs, docs/design/shared/verb-cohesion.md 8.1.

Standalone: verb cohesion V2 row 8.1 rename; no story owns the verb grammar work
