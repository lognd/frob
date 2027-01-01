+++
id = "01MB9DQ8EEW8S9FEGP1E8R2HQ9"
title = "grimble: where claim parse and lowering to per-pair never members (claim-compaction S1+S2)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MB9C04G3TTWZ8GXEZ4892CAZ"
reporter = "lognd"
created = "2027-01-01T20:05:38Z"
updated = "2027-01-01T20:05:38Z"

[[acceptance]]
text = "Given a model whose nodes carry attr layer and the claim never A depends on B where attr layer of A <= attr layer of B; When grimble checks it Then it lowers to one never X depends on Y member per ordered pair, named crate_fence[X, Y], with the findings of hand-written twins, MDL009 where-shape/where-not-number/where-vacuous/where-test-node, and MDL000 near misses with fix lines"
bound = false
+++

## Start here
docs/design/grimble/claim-compaction.md sections 4.1 to 4.3 and 9 (slices S1, S2). Code: crates/grimble-model/src/{ast,parse,check,text,keywords}.rs; tests crates/grimble-model/tests/it/where_claim.rs.

## Acceptance
Given a model whose nodes carry attr layer and a where claim
When grimble checks the model
Then members equal the hand-written twins' findings (Q1/Q2), and > or >= or A.layer or layer(A) or layered by are refused with MDL000 naming the canonical form.
