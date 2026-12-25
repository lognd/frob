+++
id = "01MAPTA8SV9BCK7N7EB09TZS3N"
title = "GRL: the full name of a call, also through an alias, a typed variable and a factory"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:10Z"
updated = "2026-12-25T14:40:56Z"
idempotency_key = "open-2026-12-L28"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-symbols/**", "crates/gob-caps/**", "crates/grimble-bind/src/caps/**", "crates/gob-plan/**", "packs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9ANGDGS7GXNDSB9QNN5K"

[[acceptance]]
text = '`import redis as r; r.Redis().set(..)`, a variable with a type, and a value from a factory (`gives = "sqlite3.Connection"` in the row of `sqlite3.connect`, or the written return type of our own function) have a fixture each in Python and TypeScript'
bound = false

[[acceptance]]
text = "Type unknown, last word right and the library imported in that file: one Unresolved, `unresolved-edge`. In every other case it is not that function: `prices.keys()` in a file without redis is nothing"
bound = false

[[acceptance]]
text = "What a language brings along stands under its module: `builtins.open`, `globalThis.fetch`"
bound = false

[[acceptance]]
text = "`[[signature]]` with `lang`, `names`, `params`, `defaults` may stand in every pack, has no class and says nothing about effects"
bound = false

[[acceptance]]
text = "One table feeds permissions and rules; CAP001 finds the same places as before, and a difference is listed in the ticket"
bound = false

[[acceptance]]
text = "SEC101 names its functions of requests and httpx, and its examples import them"
bound = false
+++

`c.function` is the full name a call resolves to (`redis.Redis.set`). Cut off from L08 (~KZ89MH0), because the missing arguments of L03 (~BEFMYXZ) need it first. The lists that stand in the code today (`receiver_family` in atoms.toml, `DRIVERS` in caps/db.rs) become rows. GX02TY9 is part of this.

Words: function, signature, gives.

Decided in D50, D52 (docs/design/shared/open-points-2026-12/03-language.md#d50, #d52). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L28.

no-story: the story behind it is the decision page; this ticket builds one part of it.
