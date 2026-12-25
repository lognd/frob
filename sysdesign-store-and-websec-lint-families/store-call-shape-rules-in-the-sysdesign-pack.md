+++
id = "01M3AXSD9STSFC2MR8M369JNE8"
title = "STORE call-shape rules in the sysdesign pack"
type = "task"
category = "todo"
priority = "low"
parent = "01M38BCP8YSPMT8SG9Y3VM7F8C"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:41:08Z"
aliases = ["T-6457"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted"]
+++

Every research row tagged `Static: yes` in scratchpad/db-paradigm-
research.md whose detector needs nothing beyond the call site itself
<!-- frob:waive DOC006 reason="future-facing: created by this ticket or its scaffold" -->(scratchpad/DB-PARADIGM-ASSESSMENT.md's tier 1, "call shape alone,
positive control trivial"). Grouped one leaf per client library so scope
stays disjoint: redis, mongo (pymongo/motor/mongoose), dynamodb (boto3),
neo4j, elasticsearch, clickhouse/timescale/influx, s3, and relational-
paradigm-misuse rows (distinct from the query-optimization SQL10x-130
family -- these are paradigm-fit rows: DB-as-queue, blob-in-relational,
recursive-CTE-as-graph-traversal, not join/index-shape rules). Every rule
leaf is blocked by T-STORE-101-SCAFFOLD, which owns client-library
detection, the shared findings-function shape, and gate/id wiring so no
individual rule leaf re-does that plumbing.


frob:waive DOC006 reason="future-facing paths: every file named here is created by this ticket or its scaffold, none exists on dev yet"
