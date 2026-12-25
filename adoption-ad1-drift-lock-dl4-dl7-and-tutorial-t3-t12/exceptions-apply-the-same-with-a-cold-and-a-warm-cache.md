+++
id = "01M3DG64C415V7ZKC0YGS46EFY"
title = "Exceptions apply the same with a cold and a warm cache"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "agent"
created = "2026-09-26T00:00:00Z"
updated = "2026-12-25T14:46:13Z"
aliases = ["T-6532"]
labels = ["v1-cluster:B3c", "triage:accepted"]
scope = ["src/frob/gates/_waive.py", "src/frob/strata/_selfconform.py", "src/frob/graph/cache.py", "tests/unit/strata/test_sys113_waiver_determinism.py", "docs/design/rules.md"]

[[acceptance]]
text = "Both runs report identical accepted sets"
bound = false
+++

Add a test that runs check twice, without and with cache, over code and model `accept`/`exempt` lines. `explain FINGERPRINT` names the matching line.

Why this text is new: waive and `sys audit` go; only the determinism test for exceptions remains in v2. Decided in FL22, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl22, #fl23). The old text stands in the history of this ticket.
