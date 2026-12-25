+++
id = "01MAPTAN53F95PXW56VCGZAPZP"
title = "GRL: where a result goes (`feeds`), keys of more files, and what runs after an error"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:22Z"
updated = "2026-12-25T14:40:22Z"
idempotency_key = "open-2026-12-L09"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-symbols/**", "crates/gob-ir/src/defuse.rs", "crates/gob-plan/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA3Z251ASGVCMYYBCD8HT"

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "SQL110 of D52 fires on a query inside a loop over the rows of another query and is silent when the loop runs over something else"
bound = false

[[acceptance]]
text = "Through another function `feeds` answers cannot tell, with the name of that function"
bound = false

[[acceptance]]
text = "A file with three YAML documents gives the keys of all three; list items count in `path`"
bound = false

[[acceptance]]
text = "`Branch` with the role `catch` works in Python, TypeScript, Rust (`Err`), Java and C#"
bound = false

[[acceptance]]
text = "`d feeds c` also holds when `c` is called on what `d` gave back (STORE107 of D64 is the test)"
bound = false
+++

Three facts more: `q feeds l` inside one function, `Key` for object literals, named arguments and every document of a YAML file, and the role `catch` of a branch.

Words: feeds, Key, catch.

Rules: SQL110.

Decided in D52 (docs/design/shared/open-points-2026-12/03-language.md#d52). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L09.

no-story: the story behind it is the decision page; this ticket builds one part of it.
