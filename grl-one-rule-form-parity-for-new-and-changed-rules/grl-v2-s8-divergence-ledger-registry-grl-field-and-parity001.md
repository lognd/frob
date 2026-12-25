+++
id = "01MADZH23Z9J7S0QC18494G0KM"
title = "GRL v2 S8: divergence ledger, registry grl field and PARITY001 gate"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:18:05Z"
updated = "2026-12-23T04:30:24Z"
labels = ["standalone"]

[[acceptance]]
text = "parity-divergences.toml with rule, cases, kind, reason, ticket, expires; harness fails on unlisted divergence, missing ticket, stale entry, expired entry, or growth over the shrink-only baseline; registry grl field plus fail-closed PARITY001 gate; frob rule new emits both forms"
bound = false
+++

Standalone: GRL v2 design (docs/design/shared/grl-v2, branch design/grl-v2) roadmap slice S8: divergence ledger and parity gate
