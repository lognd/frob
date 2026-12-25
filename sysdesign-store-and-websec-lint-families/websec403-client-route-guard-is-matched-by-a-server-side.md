+++
id = "01M38BCNC47JQEWMEGB0S9ZR42"
title = "WEBSEC403: client route guard is matched by a server-side check"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MA2PTCHWCT8EHXTRFS62YRSH"
reporter = "human"
created = "2026-09-24T00:00:00Z"
updated = "2026-12-25T14:41:42Z"
aliases = ["T-5508"]
labels = ["v1-cluster:B2", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/webapp/_websec_authz_routes.py"]

[[acceptance]]
text = "A guarded client route with an unguarded server route fires"
bound = false

[[acceptance]]
text = "A guarded pair is clean"
bound = false
+++

A GRL rule matches admin `Entry` of kind ui against the api entries and their `verify` effects.

Why this text is new: Routes are `Entry` facts and the rule lives in the websec pack, not in Python under src/frob. Decided in D52, D57 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d57). The old text stands in the history of this ticket.
