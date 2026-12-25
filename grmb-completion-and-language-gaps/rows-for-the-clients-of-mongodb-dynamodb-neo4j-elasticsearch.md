+++
id = "01M3AXSD9RZ5GY6YQ2MDV558BD"
title = "Rows for the clients of MongoDB, DynamoDB, Neo4j, Elasticsearch, ClickHouse and S3"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:49:02Z"
aliases = ["T-6456"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/vet/_capability_registry/_kinds.py", "src/frob/vet/_capability_registry/_matrix.py", "src/frob/vet/_capability_registry/_store_clients.py"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7YZNPPSYE1DAZ2MT42"

[[links]]
kind = "blocked-by"
target = "01MAPTANRYY3ZMZ7HN3DTYVWEB"

[[acceptance]]
text = "Each of the six clients has a fixture that shows effect, `op` and `table`"
bound = false

[[acceptance]]
text = "Each product has its `[[engine]]` row, and `atomic` over two writes is refused where the row names no transactions"
bound = false
+++

Each call becomes a `db.*` or `cache.*` effect with `op`, `table`, `key` and `ttl` where the call says it, and each product gets its `[[engine]]` row. One fixture per client. Needs L10 (~DTYVWEB).

Why this text is new: D53: rows, not capability kinds per product. Decided in D53 (docs/design/shared/open-points-2026-12/03-language.md#d53). The old text stands in the history of this ticket.
