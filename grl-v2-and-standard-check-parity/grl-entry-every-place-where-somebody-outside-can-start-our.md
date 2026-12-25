+++
id = "01MAPTA3Z251ASGVCMYYBCD8HT"
title = "GRL: `Entry`, every place where somebody outside can start our code"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:05Z"
updated = "2026-12-25T14:40:05Z"
idempotency_key = "open-2026-12-L07"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-frameworks/**", "crates/gob-plan/**", "crates/gob-symbols/**", "crates/grimble-check/**", "packs/grimble-websec/rules/**"]

[[links]]
kind = "blocked-by"
target = "01MANDD295MS66SMH0NZTYHK91"

[[links]]
kind = "blocked-by"
target = "01MAPT9ANGDGS7GXNDSB9QNN5K"

[[acceptance]]
text = "Fields `kind`, `key`, `unit`, `framework`, `step` as in the table of D52; `serves_a_request` stands once in the shipped library"
bound = false

[[acceptance]]
text = "Rows and manifests fill it; the model starts nothing and fills only `step`. A step that no way in reaches stays PLAN046"
bound = false

[[acceptance]]
text = "What a framework runs before the function (middleware, decorators, `Depends`) counts as called by the entry"
bound = false

[[acceptance]]
text = "A framework in a manifest without rows, or a port opened where no way in was read, is one `no-route-table` per package and says how many rules and files wait; a node without any way in is `no-start`"
bound = false

[[acceptance]]
text = '`accept no-route-table at "PLACE" owner= until= because=` works; so does a `link` in the model with the list of ways in'
bound = false

[[acceptance]]
text = "`read: N ways in` stands in every run, also when N is 0"
bound = false

[[acceptance]]
text = "The ROUTE rules that match names today are rewritten to `Entry` in this change and find at least the same true places"
bound = false

[[acceptance]]
text = "A route the framework itself brings along (`/docs` of FastAPI) is an entry like the others"
bound = false
+++

One kind for routes, commands, jobs, topics, schedules and pages, filled by rows per framework, by manifests and by the steps of the model. It uses the walk of N31 (ZTYHK91). First the frameworks that are read today (FastAPI, Flask, Express, axum, Next.js, React Router); Django is new here. BRG0VTQ adds the middleware of Express.

Words: Entry, no-route-table, no-start.

Decided in D52, D32 (docs/design/shared/open-points-2026-12/03-language.md#d52; docs/design/grimble/review-2026-12/01-decisions.md#d32). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L07.

no-story: the story behind it is the decision page; this ticket builds one part of it.
