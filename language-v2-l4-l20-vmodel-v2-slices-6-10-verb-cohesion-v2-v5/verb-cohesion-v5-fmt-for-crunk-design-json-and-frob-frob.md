+++
id = "01MA2PVMK91FM637R8GGMSNXNZ"
title = "verb cohesion V5: `fmt` for crunk design JSON and frob `frob.toml`/ledger text; `init --fix`; `frob init --with`"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:56Z"
updated = "2026-12-18T07:23:01Z"
idempotency_key = "e0-slice-V5"

[[links]]
kind = "blocked-by"
target = "01MA2PVHT3TA0S6SRYQ1Q38789"

[[acceptance]]
text = "init --fix and frob init --with work and are documented"
bound = true

[[acceptance]]
text = "fmt covers crunk design JSON and frob.toml/frob-baseline.toml; ledger text is left to ticket doctor (amended: shipped commit 3d19598efe and fmt_cmd.rs record that decision)"
bound = true
+++

Slice V5 of docs/design/shared/verb-cohesion.md. Needs: V2.
