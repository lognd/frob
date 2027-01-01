<!-- mdtest: rule=HIST003 -->
# HIST003 arch-shotgun-surgery

A model node whose changes co-change with four or more partner nodes in git history.

## What it does

Reads the history window of HIST001 (the last 2000 transactions, a ticket id grouping commits, anchored at the merge-base with the base branch) and counts, for each node, the partner nodes whose pair passes the HIST001 measure test: at least 10 shared transactions, at least 20 seen for each node, confidence s / min(n_A, n_B) at least 0.30 and lift at least 2.0. A node with four or more such partners is reported (Mo et al. use 4 for their crossing pattern; Palomba et al. flag a method that co-changes with methods in more than 3 classes). Unlike HIST001 it counts a partner whether or not a flow, `depends on` or code path is declared: declared fan-out does not excuse change fan-out. A pair where one node's files lie inside the other's (a test node beside its code node) is not a partner. The rule never gates the check: a reported node is a non-required Unresolved (reason `history-cochange`) that a developer reads and either fixes or accepts with a reason.

The message names the node and every partner with its counts. On a shallow clone with too little history the rule reports a non-required Unresolved (reason `history-shallow`) naming the fix (`fetch-depth: 0` in CI, or `git fetch --unshallow`).

## Why it matters

A node that moves together with four others turns every feature into a round of edits across the repository: each change drags its partners along, and the one forgotten partner is the next bug. The model may declare every one of those flows and the fan-out is still real.

## Remedy

Split what the partners need from the node, or give the shared knowledge one owner the partners read. A prelude or facade that every feature touches by design is a legitimate exception: adopt the finding naming why. Next: `grimble explain HIST001` for pairs with no declared relation, `grimble explain HIST002` for pairs a claim keeps apart. Learn: `grimble tutorial flows`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb config="hub"
node core { owns "core/**"; } // unresolved[history-cochange]: "4 partners"
node part0 { owns "part0/**"; }
node part1 { owns "part1/**"; }
node part2 { owns "part2/**"; }
node part3 { owns "part3/**"; }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb config="few"
node core { owns "core/**"; }
node part0 { owns "part0/**"; }
node part1 { owns "part1/**"; }
node part2 { owns "part2/**"; }
```

### Unresolved case 3

```grmb expect=unresolved file=design/model.grmb config="hub shallow"
node core { owns "core/**"; }
node part0 { owns "part0/**"; }
node part1 { owns "part1/**"; }
node part2 { owns "part2/**"; }
node part3 { owns "part3/**"; }
```
