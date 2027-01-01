<!-- mdtest: rule=HIST001 -->
# HIST001 arch-hidden-cochange

Two model nodes change together in git history, and the model declares no flow, `depends on` or code path between them.

## What it does

Reads the last 2000 transactions of the git history (a ticket id groups commits; a commit without one is its own transaction; bulk changes, generated files and release commits are dropped), anchored at the merge-base with the base branch so the change under review is never in its own window. Each changed path is mapped to the model node whose `owns` globs cover it (the node owning the fewest files when several do). For every pair of nodes it counts s, the transactions touching both, n_A and n_B, the transactions touching each, and N, the window size. A pair is reported when all of these hold:

- both nodes were touched in at least 20 transactions and the pair shares at least 10
- the larger confidence is at least 0.30: s / min(n_A, n_B)
- the lift is at least 2.0: s x N / (n_A x n_B), so a pair that only looks coupled because both sit in a busy hub is not reported
- no directed path of flows, `depends on` relations or Cargo dependencies leads from either node to the other, directly or through others (co-change along a path is ripple, ordinary interface churn)
- no `never` claim names the pair (HIST002 judges those) and neither node's files lie inside the other's (a test node beside its code node)

The message prints the counts and the last five shared transactions, so one `git show` checks them. The history is a fact about the past, so the rule can never make a claim proven or refuted, and it never gates the check: a reported pair is a non-required Unresolved (reason `history-cochange`) that a developer reads and either fixes or accepts with a reason. On a shallow clone, when fewer transactions than the window are reachable, the rule reports a non-required Unresolved (reason `history-shallow`) naming the fix (`fetch-depth: 0` in CI, or `git fetch --unshallow`).

## Why it matters

Files that always change together share knowledge the model does not show: a format, a constant, a protocol re-encoded on both sides. The next change to one of them breaks the other, and nothing in the declared architecture warns you.

## Remedy

Declare the relation if it is real (a `flow` between the nodes, or `depends on`), or remove the hidden coupling: move the shared knowledge into one owner, or share a constant both sides import, which turns hidden coupling into a visible code edge. If the pair is coincidental (a generator and its subject, a lint sweep), adopt it with the reason. Next: `grimble explain HIST002` for pairs a claim keeps apart, `grimble explain SYS013` for code edges with no flow. Learn: `grimble tutorial flows`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb config="hidden"
node app { owns "app/**"; } // unresolved[history-cochange]: "changed together"
node billing { owns "billing/**"; }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb config="hidden related"
node app { owns "app/**"; }
node billing { owns "billing/**"; }
flow pays : app calls billing;
```

### Clean case 3

```grmb expect=clean file=design/model.grmb config="hidden tests"
node app { owns "app/**"; }
node app_tests { owns "app/tests/**"; }
```

### Unresolved case 4

```grmb expect=unresolved file=design/model.grmb config="hidden shallow"
node app { owns "app/**"; }
node billing { owns "billing/**"; }
```
