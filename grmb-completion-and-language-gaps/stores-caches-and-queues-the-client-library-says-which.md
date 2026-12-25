+++
id = "01MAPTANRYY3ZMZ7HN3DTYVWEB"
title = "Stores, caches and queues: the client library says which product it is"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T14:40:23Z"
updated = "2026-12-25T14:40:23Z"
idempotency_key = "open-2026-12-L10"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-caps/**", "crates/gob-symbols/**", "crates/grimble-bind/**", "crates/grimble-model/**", "packs/grimble-sysdesign/**"]

[[links]]
kind = "blocked-by"
target = "01MAN76WZVZRMN20HZW0AWK372"

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "The table of D53 (what `reads` and `writes` allow for a store, a cache and a queue) is a test"
bound = false

[[acceptance]]
text = "`idempotent` and `atomic` read `op`: a `set` may be repeated, an `incr` may not; two writes to a product without transactions refuse `atomic`"
bound = false

[[acceptance]]
text = "The store a call means is the node that holds the entity of its table (`code_name`, else its own name); a call without a table means the node its client is bound to, else the only one a flow leads to. Several are Unresolved and print the line to write; none is CAP001"
bound = false

[[acceptance]]
text = "Opening a pool, `begin`, `commit`, `rollback` and `SET` belong to the connection: whoever has any flow to that store may do it"
bound = false

[[acceptance]]
text = "`db.ddl` outside the files of the store node needs a `may` with a reason"
bound = false

[[acceptance]]
text = "GUAR016 fires on 25 connections x 10 copies against 200 and names both files"
bound = false

[[acceptance]]
text = "`store.read`, `store.write`, `store-redis` and `attr engine` are answered as wrong guesses"
bound = false

[[acceptance]]
text = "A contract that an entity holds and that also travels through a queue needs a flow that reads this entity; otherwise PLAN060 says so at the entity"
bound = false

[[acceptance]]
text = "`14 tables, 3 without an entity` stands in the last line of a check, and `next` prints the finished `entity` line"
bound = false

[[acceptance]]
text = "`h inside t` holds for a call that stands where a transaction is open: in a `with` block, in the function that `$transaction` gets, under `@transaction.atomic`, between `BEGIN` and `COMMIT` in one function; `atomic` reads the same stretch (E7QEN3V). SQL115 of D53 ships as a hint"
bound = false

[[acceptance]]
text = 'STORE106 fires on `r.set(k, v)` (Python) and `redis.set(k, v)` (ioredis, node-redis) and is silent with `ex=`, `px=`, `"EX", 60`, `{ EX: 60 }` and `setex`'
bound = false

[[acceptance]]
text = "`op` is a closed list; `scan` is a SELECT without `=` or `IN` in its WHERE and without aggregates"
bound = false

[[acceptance]]
text = "In files that the node of a store owns nothing asks for a permission `db.*`"
bound = false
+++

New effects `cache.read`, `cache.write`, `queue.send`, `queue.receive`, `db.transaction`, `db.pool`, one `[[engine]]` row per product, and the closed list `op`. No attribute `engine`, `shards` or `write_volume` comes into the model.

Words: cache.read, cache.write, queue.send, queue.receive, db.pool, engine.

Rules: GUAR016 STORE106.

Decided in D53 (docs/design/shared/open-points-2026-12/03-language.md#d53). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L10.

no-story: the story behind it is the decision page; this ticket builds one part of it.
