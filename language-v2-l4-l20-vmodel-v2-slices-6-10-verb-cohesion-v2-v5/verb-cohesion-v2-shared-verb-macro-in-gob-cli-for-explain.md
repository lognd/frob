+++
id = "01MA2PVHT3TA0S6SRYQ1Q38789"
title = "verb cohesion V2: Shared-verb macro in gob-cli for `explain`, `doctor`, `status`, `config`, `rule`; delete `compile`, `rule show`, crunk `fix`; `rule list`/`rule words`"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:53Z"
updated = "2026-12-18T07:22:59Z"
idempotency_key = "e0-slice-V2"

[[acceptance]]
text = "rule list and rule words exist and the generated reference matches"
bound = true

[[acceptance]]
text = "explain, doctor, status and the rule verbs agree across the products that register them (rule check, rule words in frob and grimble, rule list in crunk); compile, rule show and crunk fix are removed (amended: shipped commit 1640e5f402 delivered this through shared gob-cli helpers (rule_pages, flag_docs), not one macro)"
bound = true
+++

Slice V2 of docs/design/shared/verb-cohesion.md. Needs: none.
