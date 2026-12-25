+++
id = "01MAPTAA29EW9E6TASSKZ89MH0"
title = "GRL: `Effect`, a library call that does something outside"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:11Z"
updated = "2026-12-25T14:40:11Z"
idempotency_key = "open-2026-12-L08"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-symbols/**", "crates/gob-caps/**", "crates/grimble-bind/src/caps/**", "crates/gob-plan/**", "packs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA8SV9BCK7N7EB09TZS3N"

[[acceptance]]
text = "One table feeds permissions and rules; a test holds that an effect a rule sees is the effect CAP001 sees"
bound = false

[[acceptance]]
text = "A statement put together at run time is one `opaque-value`; one into which a value is pasted is known, and SQL101 to SQL104 report it"
bound = false

[[acceptance]]
text = "Every shipped rule that matches a bare name or code text of a call is rewritten to `function` or `Effect` in this change, and its examples get the import and a typed receiver; STORE103 gives up its example with an f-string"
bound = false

[[acceptance]]
text = "`read: N statements in M files` stands in every run"
bound = false

[[acceptance]]
text = 'An `Effect` has the slots of its row as fields, under their names; the variable of `env.read` is `key`. `os.getenv("A")`, `os.environ["A"]`, `process.env.A` and `import.meta.env.A` are the same effect, and SHOP010 of D52 is the test'
bound = false

[[acceptance]]
text = "`limit` comes from the statement (LIMIT, FETCH FIRST, TOP) or from the call on the result that the row names as `limit_by`"
bound = false
+++

`Effect` is a library call that does something outside, with `node`, `statement` and what its row fills in: `engine`, `table`, `op`, `key`, `ttl`, `host`, `timeout`, `size`, `limit`. One `Effect` is one call, one operation and one table: a statement that reads two tables is two. The rows are the ones that permissions use already; which function a call means says L28 (~09TZS3N).

Words: Effect, function, opaque-value.

Rules: STORE101.

Decided in D52, D53 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d53). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L08.

no-story: the story behind it is the decision page; this ticket builds one part of it.
