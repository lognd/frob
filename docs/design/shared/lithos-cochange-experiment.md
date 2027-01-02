# lithos co-change experiment: HIST001 to HIST003 against the section 4 predictions

> **Status:** draft | **Owner:** frob, grimble | **Audience:** contributor | **Written:** 2027-01-02 against `origin/working`. Measurement note; it changes no threshold.

Ticket 01MB9EGBFNV1XZ0Q7XTK1ZDPP5 (T7 of [smell-litmus-research.md](smell-litmus-research.md)). Results note; nothing here changes a threshold.

## What was run, and what was not

| Item | Detail |
|---|---|
| Subject | A fresh clone of `github.com/lognd/lithos` at `73251bc0fa7` (2027-01-01). The local copy named in the brief (`Projects/Personal/lithos`) does not exist on this machine, so the public repository was cloned into a scratch directory and deleted afterwards. The real lithos repository was not touched. |
| History | 1,532 non-merge commits from 2026-12-12 to 2027-01-01 (three weeks). After ticket grouping (`(~HANDLE)` in the subject) and the skip and noise rules: 1,177 transactions; 66 dropped as bulk; **1,111 kept** (window 2,000, so the whole history is the window). |
| Tools | `frob refactor list --cochange --window all` and `grimble check` from branch `dev/lithosexp` (base `origin/working` d1cbe0fe281), built dev profile. |
| Unit | Model nodes through their `owns` globs (33 crate nodes plus `repo_support`). Nodes are whole groups for cuprite and quartzite, and one node per crate for regolith, lithos, feldspar and sim. |

**Could not run as is.** With the model as committed, `grimble check` reports 605 MDL000 errors (the pre-v1 spellings `noflow`, `namespace`, `vmodel`, `realizes`, arrow flows) and no HIST rule produces a row. To exercise the rules the scratch clone's `design/model.grmb` was migrated mechanically: `namespace X` flattened to `X_name` node names, `noflow A -> B` to `never A flows to B` (143 of the 144 claims; the regex missed one), and the 201 flows dropped. The other model files (caps, requirements, usecases, toolchain) were moved out of the model root. The flows were dropped because the `A reads B` spelling needs a body I did not work out; this cannot hide a HIST001 finding, since flows only remove HIST001 candidates, and HIST002 and HIST003 do not read flows. The migrated model is therefore a model of nodes, owns and claims only.

**Independent cross-check.** Because the rules print only findings, the s, c and lift values below come from a separate script (transaction grouping, bulk filter, rename following, most-specific `owns` glob) run on the same clone. It agrees with grimble on the outcome (zero findings for all three rules).

## Results

grimble (`grimble check`, migrated model): HIST001 examined 64 subjects, HIST002 143 claims, HIST003 33 nodes. **Findings: 0, 0, 0.** No Unresolved either (the clone is not shallow).

`frob refactor list --cochange` (crate granularity, 633 transactions that touch a crate):

| Settings | Pairs |
|---|---|
| defaults (30 percent, support 10, lift 2) | 0 |
| 20 percent, support 5, lift 1.5 | 0 |
| 10 percent, support 3, lift 1 | 1: lithos + regolith, s 8 of 47 and 98, lift 1.10 |

Note that `--cochange` groups lithos by its top-level crate group (`crates/<group>/...`), not by the individual crate, so it is coarser than the model nodes here.

Node-level co-change, the strongest pairs (s, n_A, n_B, max confidence, lift):

| Pair | s | n_A | n_B | c | L | Declared flow |
|---|---|---|---|---|---|---|
| quartzite, repo_support | 142 | 376 | 518 | 0.38 | 0.81 | none (a non-crate node) |
| cuprite, repo_support | 76 | 166 | 518 | 0.46 | 0.98 | none |
| lithos.conformance, quartzite | 13 | 28 | 376 | 0.46 | 1.37 | none |
| lithos.magnetite, quartzite | 11 | 14 | 376 | 0.79 | 2.32 | yes |
| cuprite, quartzite | 7 | 166 | 376 | 0.04 | 0.12 | none (and a claim) |

Only five nodes reach n >= 20: cuprite (166), quartzite (376), repo_support (518), regolith.syntax (38), lithos.conformance (28). Every regolith crate other than syntax was touched in fewer than 20 transactions.

## Against the section 4 predictions

| Prediction | Outcome |
|---|---|
| 1. HIST001 nearly silent by construction, because the flows are the Cargo graph | Confirmed, but for a different reason than predicted. It is silent at the defaults, and also at s >= 5, c >= 0.20, L >= 1.5, n >= 10. The pairs that would qualify on counts alone involve `repo_support` (lift about 1), which is the hub. The n >= 20 and L >= 2 gates do the work, not the flow coverage. The candidates that pass on lift (lithos.magnetite with quartzite, L 2.32) already have a flow. |
| 2. HIST002 is the valuable one | Not confirmed on this history. Of 82 distinct claim pairs, 12 co-changed at all; none reaches s >= 10. The largest is cuprite and quartzite (s 7, c 0.04, L 0.12, below chance). The pairs with L in the tens (lithos.io and lithos.magnetite, 3 of 6 and 14) have n far under 20, so they are single-digit coincidences. No hand-encoded layer-0 format in a layer-8 consumer shows up as co-change here. |
| 3. HIST003: does `regolith.diag` fan out? | Declared flows: 27. Change partners passing the test: 0 at the defaults and 0 at the loose settings. diag was touched in 16 transactions; partners with s >= 3 are repo_support (10, L 1.34), quartzite (4, L 0.74), cuprite (3, L 1.25) and lithos.conformance (3, L 7.44 but c 0.19). So diag behaved as a stable utility, as the first branch of the prediction says. No node reaches K >= 4 (loose settings: the maximum is K = 1, for lithos.magnetite and quartzite). |

## False positives

There are none to count, because nothing was reported. The nearest thing is `repo_support`, which would dominate any looser run: it owns `*` and `design/**`, `docs/**` and `tools/**`, so a change in any crate that updates its spec or docs in the same commit co-changes with it. It has no flow and is a component node, so at a low lift floor it would be reported as hidden coupling with every crate. The L >= 2 gate removes it (lifts 0.8 to 1.4).

## What this implies about the thresholds

- The window is the limit, not the thresholds. Three weeks and 1,111 transactions, most of which touch only cuprite, quartzite or the repo support files, leave regolith, feldspar, sim and most of lithos under n = 20. The rules are silent here because they have nothing to measure, not because the design is clean. A silent result on a young history is weak evidence and should not be recorded as a pass. It is worth rerunning in a few months.
- n >= 20 and s >= 10 are the binding gates. Lowering both to 10 and 5 still produced nothing, so the defaults are not the reason for the silence.
- Group nodes hide the structure. cuprite and quartzite are single nodes covering several crates each (quartzite is 9 members per the model header), so their internal coupling is invisible and they absorb most transactions (which depresses lift for their pairs). The finest-node rule of section 4 works against a model that has coarse nodes. Lithos would get more from HIST rules after its `toolchain.grmb` refinement of quartzite into members is in the model root.
- `repo_support` (a catch-all node owning `*`) should be exempt, or excluded by `[history] exclude`, or HIST001 needs a rule that a node owning only non-code paths is skipped. It held the three highest-s pairs and stays below lift 1.2 only because it is large.
- `frob refactor list --cochange` and the HIST rules disagree on granularity (crate group against model node). For a nested workspace such as lithos, the report should group by the crate directory or by the model node.

## Not verified

- The per-rule runtime. `grimble check --only HIST001,HIST002,HIST003,HIST004` took 175 s wall on a cold cache, and the full check 8 min 13 s uncached (5.8 s cached), but nearly all of that is the binding and other rules; the history part was not timed separately. `frob refactor list --cochange` took 0.06 to 0.8 s.
- The 201 flows (HIST001's path test) and the one claim the migration regex missed.
- The real local lithos repository.
