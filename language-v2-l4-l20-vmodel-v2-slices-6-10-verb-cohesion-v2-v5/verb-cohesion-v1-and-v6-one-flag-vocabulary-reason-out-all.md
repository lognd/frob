+++
id = "01MA2TPWZ5E56T41SRHCF7Q9A1"
title = "verb cohesion V1 and V6: one flag vocabulary (--reason, --out, --all, --only, --dry-run) and the shared-verbs comparison test"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T20:22:15Z"
updated = "2026-12-17T21:53:51Z"

[[acceptance]]
text = "The three products spell shared flags the same way; no dead --mcp or --no-cache flag remains"
bound = false

[[acceptance]]
text = "One table-driven test in crates/frob/tests/it/shared_verbs.rs compares shared verbs and flags across frob, grimble and crunk"
bound = false
+++

Records the verb cohesion V1 flag-vocabulary refactor and the V6 shared-verbs test (docs/design/shared/verb-cohesion.md), whose code cited ids that were never filed.
