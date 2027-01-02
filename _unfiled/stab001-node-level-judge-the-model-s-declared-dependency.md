+++
id = "01MBA149M5VES8X4V9A67005VJ"
title = "STAB001 node level: judge the model's declared dependency edges for unstable dependencies"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T01:44:48Z"
updated = "2027-01-02T01:44:48Z"
labels = ["standalone"]

[[acceptance]]
text = "Given a model whose declared flows make a stable node depend on a less stable node, when grimble check runs, then STAB001 reports one non-gating Unresolved unstable-dependency finding naming both nodes, Ca, Ce, instability and the allowed gap, anchored at the subject node's model file"
bound = false
+++

Node half of smell-litmus-research T6 (3.6). Edges: every declared flow subject depends on its object (the model's Dependency graph). Same Martin I = Ce/(Ca+Ce) and delta = max(0.10, 1/(Ca+Ce)) as the crate level; stays a non-required Unresolved. Open question: should edges also include code edges lifted to owning nodes (Cargo-derived), or only declared flows? Conservative reading taken: declared flows only. Also open: whether reversed-verb flows (returns) should invert the dependency; taken: no, subject depends on object as in claim Graph::Dependency.

Standalone: follow-up slice of smell-litmus research T6 (node-level STAB001)
