<!-- mdtest: rule=HIST004 -->
# HIST004 arch-bug-hotspot

A model node whose share of bug-fix transactions in git history is at least 1.5 times the workspace median (off by default).

## What it does

Off by default: it runs only when the project sets a `[rules.HIST004]` severity in `grimble.toml`, and is otherwise not applicable. Reads the history window of HIST001 (the last 2000 transactions, a ticket id grouping commits, anchored at the merge-base with the base branch). A transaction is a fix when a commit subject has the Conventional Commits type `fix`, except for the scopes `ci`, `tests`, `lint`, `clippy` and `fmt`, which repair tooling and not the product. For each node with at least 30 transactions the fix share is the fixes divided by the transactions. A node is reported when its share is at least 1.5 times the median share of all such nodes; at least two nodes must qualify, and a node with no fix is never reported. The measure is relative, because the absolute share depends on how a team writes its subjects. The rule never gates the check: a reported node is a non-required Unresolved (reason `history-cochange`) that a developer reads and either fixes or accepts with a reason.

The message names the node with its fix count, transaction count and percent, and the median percent. On a shallow clone with too little history the rule reports a non-required Unresolved (reason `history-shallow`) naming the fix (`fetch-depth: 0` in CI, or `git fetch --unshallow`). When fewer than 20 percent of the transactions have a Conventional Commits subject the share means nothing, and the rule reports a non-required Unresolved (reason `history-no-convention`) instead of a clean result.

## Why it matters

Code that was fixed often is code that was wrong often: past fixes predict future ones better than most static measures. The finding is a prompt to look at why one node needs fixing more than its neighbours, not a verdict.

## Remedy

Read the recent fixes of the node for a shared cause (a missing invariant, a boundary that leaks, an untested path) and remove the cause. A node that is fixed often because it is the busiest or the newest is a legitimate exception: adopt the finding naming why. Next: `grimble explain HIST003` for nodes that drag partners along. Learn: `grimble tutorial flows`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb config="fixy"
node core { owns "core/**"; } // unresolved[history-cochange]: "bug-fix transactions"
node api { owns "api/**"; }
node store { owns "store/**"; }
node ui { owns "ui/**"; }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb config="steady"
node core { owns "core/**"; }
node api { owns "api/**"; }
node store { owns "store/**"; }
node ui { owns "ui/**"; }
```

### Unresolved case 3

```grmb expect=unresolved file=design/model.grmb config="fixy plain"
node core { owns "core/**"; }
node api { owns "api/**"; }
node store { owns "store/**"; }
node ui { owns "ui/**"; }
```
