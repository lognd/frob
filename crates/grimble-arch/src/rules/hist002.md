<!-- mdtest: rule=HIST002 -->
# HIST002 arch-cochange-against-claim

Two model nodes that a `never A depends on B` or `never A flows to B` claim keeps apart change together in git history.

## What it does

Uses the history window and the measures of HIST001 (s transactions shared, confidence s / min(n_A, n_B) at least 0.30, at least 10 shared and 20 seen each) on the node pairs under a negative claim, with the lift floor loosened to 1.5: the model has already asserted independence, so even a moderate excess of co-change contradicts the intent. It never refutes the claim (CLAIM001 still judges that on code) and never gates the check: a reported pair is a non-required Unresolved (reason `history-cochange`) that a developer reads and either fixes or accepts with a reason.

The message names the claim, the counts and the last five shared transactions: the code respects the claim, but the changes do not, so look for knowledge both sides encode. On a shallow clone with too little history the rule reports a non-required Unresolved (reason `history-shallow`) naming the fix (`fetch-depth: 0` in CI, or `git fetch --unshallow`).

## Why it matters

A layer claim checked against imports cannot see a record format re-encoded by hand in two layers. When changing one forces changing the other, the claim holds on paper while the layers are coupled in practice.

## Remedy

Find the knowledge both sides encode and give it one owner that both use. If the mirrored change is intended (both sides implement one external spec), adopt the finding naming the spec as the reason. Next: `grimble explain HIST001` for pairs with no claim. Learn: `grimble tutorial claims`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb config="claim"
node app { owns "app/**"; } // unresolved[history-cochange]: "the claim"
node billing { owns "billing/**"; }
claim apart { never app depends on billing; }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb config="claim quiet"
node app { owns "app/**"; }
node billing { owns "billing/**"; }
claim apart { never app depends on billing; }
```

### Unresolved case 3

```grmb expect=unresolved file=design/model.grmb config="claim shallow"
node app { owns "app/**"; }
node billing { owns "billing/**"; }
claim apart { never app depends on billing; }
```
