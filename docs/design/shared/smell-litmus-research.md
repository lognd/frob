# Smell litmus tests: history, structure and duplication signals a checker can compute

> **Status:** draft | **Owner:** frob, grimble | **Audience:** contributor, owner | **Written:** 2027-01-01 against `origin/working` (9000838abf3). Docs only: this page edits no other page and no code. The experiment in section 5 ran read-only over `git log`; no cargo, frob check or grimble check was run. Sources marked UNVERIFIED were not read at the URL given or not at all.

Question: which bad-code smells have an objective, mechanical litmus test (a predicate, a threshold with a reason, known false positives, and a deterministic computation from git plus source), and which of them should frob and grimble report. The owner asked in particular for mining commits for co-change between crates and modules (logical or change coupling). Short answer:

- Co-change works on this repository as a signal. Of the 93 crate pairs with at least 20 shared transactions, 92 have a direct Cargo dependency, against a 24 percent base rate over all pairs (section 5.2). The signal recovers real structure, so its rare exceptions deserve a look.
- The exceptions are few and explainable. At the proposed defaults (ticket grouping, last 2,000 transactions), two crate pairs have co-change but no Cargo path either way (section 5.8):
  - `frob-check` and `gob-product`: the adoption gap detectors. This one is worth a look.
  - `frob-ack` and `grimble`: a lint sweep, a false positive.
- Shotgun surgery appears on three small crates: `frob-ack`, `gob-product` and `gob-lock`. `frob-ack` is the ack machinery the owner has already decided to consolidate.
- The existing co-change report `frob refactor list --cochange` is too loose. On the last 300 commits it lists 142 pairs at or above 60 percent, mostly crates seen three to seven times (section 5.5).
- Eight rules are specified (section 3). Three are model-aware history rules: HIST001 hidden co-change, HIST002 co-change against a claim, HIST003 shotgun surgery. HIST004 is bug-fix density. DUP007 flags a clone changed alone, STAB001 an unstable dependency, and COH005 feature envy. The last is a `--hotspots` ordering for `frob refactor list`.
- History rules are Advisory and never required (dispute D5). DUP007, STAB001 and COH005 are functions of the source and the diff alone, so they may gate once their backtests pass.

Contents: 1 what exists, 2 catalog, 3 rule specs, 4 grimble model and lithos, 5 experiment, 6 disputes, 7 readability polls, 8 plan, 9 open questions, 10 sources.

## 1. What frob and grimble already have

Read for this page: [rule-families-neat.md](../grimble/rule-families-neat.md), [rule-families-coh.md](../grimble/rule-families-coh.md), [rules.md](rules.md), the generated pages under `docs/reference/rules/`, the audits under `docs/audits/rules-gate-*`, and the rule IDs in `crates/*/src`.

| Smell | Existing rule | Threshold today |
|---|---|---|
| long function | NEAT001 (bound tool, off), LARGE001 `arch-large-unit` | configured line limit |
| long parameter list | NEAT002 | `max_params` 5 |
| boolean flag parameter | NEAT003 | presence |
| deep nesting | NEAT004 | `max_depth` 3 |
| cognitive complexity | NEAT005 (Sonar definition, bound tool) | bound tool's |
| data clumps | NEAT008 parameter-object-candidate (later) | same N parameters across units |
| primitive obsession | NEAT021 newtype-candidate (later) | types capability |
| function cohesion | COH001 independent jobs, COH002 decision with effects, COH003 mixed abstraction levels, COH004 mixed vocabularies | see COH page |
| cyclic dependency | CYCLE001 `arch-import-cycle` | any cycle |
| duplication | DUP001 exact (3+ copies), DUP002 renamed, DUP003 index, DUP004 structural in changed files, DUP005 structural repo scan, DUP006 owner clone | see DUP pages |
| dead code | DEAD001 `arch-dead-unit` | unreferenced private unit |
| untested public code | COV001 | no reaching test |
| undeclared cross-node edge | SYS013 `sys-undeclared-flow` | any code edge without a flow |
| refuted model claim | CLAIM001 `claim-refuted` | claim evaluation |
| dependents not re-acked | AFFECT001 | signature change |

**No co-change or commit-mining rule exists.** A search of `crates/*/src` and `docs/` for co-change, logical coupling, change coupling, temporal coupling, hotspot and churn found these, and no rule:

- **R7, the co-change report.** `frob refactor list --cochange`, in [crates/frob/src/refactor_cochange.rs](../../../crates/frob/src/refactor_cochange.rs) ([refactoring.md](refactoring.md) slice R7, ticket 01MAJWJCSHH36QXRXWTBYC4X41).
  - It reads `git log --no-merges --name-only -n300` and maps paths to `crates/NAME`.
  - Its percent is shared commits over the commits of the less-changed crate, that is the larger of the two confidences. The default threshold is 60 percent, and crates seen in fewer than 3 commits are skipped.
  - It has no bulk filter, no noise paths, no ticket grouping and no model awareness, and it emits no finding.
- **J15 COCHG001 co-change partners** ([rules-gate-pass2](../../audits/rules-gate-pass2-2026-12.md)). Decision M58 ([rules-gate-decision](../../audits/rules-gate-decision-2026-12.md)) kept it as "a briefing line only" (wave 7). This page keeps that decision. The partner line stays a briefing, and section 3.9 only gives it the shared substrate.
- **I37 HOT001 hotspot weighting** ([rules-gate-pass1](../../audits/rules-gate-pass1-2026-12.md)). It was REJECTED under M47 as "an ordering aid for the backtest report", and "rejected ideas do not return without new evidence". This page does not propose a hotspot rule. Section 3.8 is an ordering flag on a report, which is the role M47 left open. Section 5.4 adds the new evidence in case the owner wants to revisit.

## 2. Catalog of litmus tests

Status words: **new** (specified in section 3), **exists** (names the rule), **later** (worth doing after section 3), **report** (a number in a report, never a finding), **reject** (reason given). "Det" is determinism from git plus source:

- **A**: exact, given the inputs.
- **B**: exact given a pinned window and fixed filters.
- **C**: depends on a convention in commit text.

### 2.1 History

| Litmus test | Predicate | Threshold (source) | Known false positives | Det | Status |
|---|---|---|---|---|---|
| Co-change without a declared relation | pair (A, B) of model nodes with support s, confidence c, lift L over a window; no flow, no `depends on`, no code edge between them | s >= 10, max(c) >= 0.30, L >= 2.0, each node >= 20 transactions (code-maat min-coupling 30, min-shared-revs 5, min-revs 5; ROSE min support 3; experiment 5.2) | generator and generated, test node inside the code node, shared manifest or lock, rename waves, tangled commits (Herzig and Zeller: up to 15 percent of fixes tangled) | B | new HIST001 |
| Co-change across a `never` claim | as above, for a pair under `never A depends on B` or `never A flows to B` | s >= 10, max(c) >= 0.30, L >= 1.5 (looser: the model already says the pair should be independent) | same as above; an intentional mirrored change (a protocol both sides implement from a spec) | B | new HIST002 |
| Shotgun surgery (co-change fan-out) | node A with K partners each passing the HIST001 pair test, declared or not | K >= 4 (Mo et al. TSE crossing threshold 4; Palomba et al. HIST: a method co-changing with methods in more than 3 classes) | a utility or prelude everyone edits when adding a feature; a manifest node | B | new HIST003 |
| Divergent change | one node whose changes split into two or more groups of sub-units that never co-change with each other | Palomba et al.: 2+ method sets of size >= 3 | needs symbol-level history (hunks to symbols) | B | later (after gob-symbols hunk attribution) |
| Hotspot: churn x complexity | rank files by commits in window x size or complexity | ordering only (Tornhill; CodeScene hotspots; Feathers) | big generated or table files; a file mid-refactor | B | report, section 3.8 (HOT001 rejected as a rule, M47) |
| Bug-fix density | share of a node's transactions whose subject is a `fix` type | >= 1.5 x the workspace median and >= 30 transactions (this page; experiment median 0.38) | `fix(ci)`, `fix(tests)`, lint fixes counted as bugs; repos not using Conventional Commits | C | new HIST004, Advisory |
| Partner left behind | the change under review touches A but not B, where conf(A to B) >= 0.5 | ROSE error-prevention setting: confidence 0.9, support 3 | partners that need no edit this time | B | exists as decision M58: briefing line only |
| Change entropy | Hassan's normalized entropy of a period's changes over files | report only | period choice | B | report (later) |
| Diffusion of one change | nodes, directories and files touched by the change under review (Kamei et al. NS, ND, NF) | none firm | a deliberate cross-cutting rename | A | later: a function of the diff, could become a ticket-scope check |
| Author or ownership fragmentation | minor contributors (under a share) per node (Bird et al. 2011) | the 5 percent share is UNVERIFIED | here one identity wrote 33,044 of 33,543 commits (98.5 percent), because agents commit as the owner | B with mailmap | reject for frob; optional for multi-author repos |
| Test and code co-change absence | share of a crate's source-touching commits that also touch a test file | none | Rust inline `#[cfg(test)]` modules live in the source file, so the file-level proxy undercounts (gob-check 0.08, gob-languages 0.00 in 5.4) | B | reject; COV001 measures reach directly |
| Dead after last touch | unit untouched for N months and weakly referenced | none | stable code is not bad code | B | reject; DEAD001 covers unreferenced |
| Unstable interface | a file with more than 10 dependents, many co-changing with it more than 2 times (Mo et al. TSE defaults) | 10 and 2 (Mo et al.) | widely used value types that grow fields | B | later (needs file-level dependents from gob-symbols) |

### 2.2 Structure

| Litmus test | Predicate | Threshold (source) | Known false positives | Det | Status |
|---|---|---|---|---|---|
| Stable dependencies principle | A depends on B and I(B) > I(A) + delta, with I = Ce/(Ca+Ce) (Martin) | delta = max(0.10, 1/(Ca+Ce) of the dependent): the violation must survive removing any one edge (this page; Martin gives none) | a leaf crate meant to be volatile but depended on by a test harness; facade crates | A | new STAB001 |
| Distance from the main sequence | D = abs(A + I - 1) | NDepend: above 0.7 "might be problematic" | abstractness has no settled Rust meaning (traits? generics?) | A | report |
| Fan-in and fan-out | Henry and Kafura: length x (fan-in x fan-out)^2 | none firm | dispatchers, registries | A | report; COH002 and NEAT031 cover dispatch-site logic |
| God module | Lanza and Marinescu God Class: ATFD > 5, WMC >= 47, TCC < 1/3 (PMD GodClassRule constants) | as stated | tables, generated code | A | later; LARGE001 and COH001 cover most cases |
| Feature envy | a function's accesses to foreign-module items outnumber its own: ATFD > FEW, LAA < 1/3, FDP <= FEW (Lanza and Marinescu; PMD FEW = 5) | ATFD > 5, LAA < 1/3, FDP <= 5 | adapters, `From` and `Display` impls, mappers, test helpers | A | new COH005 |
| Cyclic strata | crate or file cycle; levelization (Lakos; Sonargraph NCCD) | any cycle | none at crate level (cargo forbids) | A | exists CYCLE001; NCCD as report |
| Propagation cost | share of node pairs linked directly or transitively (MacCormack, Rusnak, Baldwin) | none | none | A | report |
| Long parameter list | parameter count | frob 5; Sonar S107 7; PMD ExcessiveParameterList 10 | builders, FFI | A | exists NEAT002 |
| Data clumps | same N parameters across units | NEAT page | | A | exists NEAT008 |
| Primitive obsession | repeated primitive-typed IDs and units | | | A | exists NEAT021 (later) |
| Deep nesting | nesting depth | frob 3 (Sonar S134 3 is UNVERIFIED) | | A | exists NEAT004 |
| Cyclomatic complexity | McCabe v(G) | PMD `methodReportLevel` 10; whether McCabe 1976 itself names 10 is UNVERIFIED | correlates strongly with size (Herraiz and Hassan 2010, UNVERIFIED figures) | A | bound tool; NEAT005 preferred |
| Cognitive complexity | Campbell's increments for flow breaks and nesting | Sonar S3776 15 (sonar-java source) | match tables | A | exists NEAT005 |

### 2.3 Duplication

| Litmus test | Predicate | Threshold (source) | Known false positives | Det | Status |
|---|---|---|---|---|---|
| Exact, renamed, structural clones | token or shape equality | jscpd 50 tokens and 5 lines; DUP pages | | A | exists DUP001-006 |
| Clone changed alone | the change under review edits a unit in a clone class and edits none of its siblings | Juergens et al.: "about every second to third unintentional change to a clone leads to a fault"; 52 percent of clone groups had inconsistencies | deliberate divergence (the sibling should not get the fix) | A | new DUP007 |
| Clone genealogy churn | clone classes whose members change inconsistently over the window | Kim et al.: only 27-38 percent of genealogies changed consistently | short-lived clones disappear on their own (Kim et al.: 54-72 percent within about 8 check-ins) | B | report |

## 3. Rule specifications

Fields follow the generated rule pages: family, product, severity, tier, scope, fix, polarity, must_measure. "Evidence" is what a finding may support. No history finding can make a grimble claim proven or refuted, and none feeds CLAIM001.

### 3.0 The shared history substrate (used by 3.1 to 3.4, 3.8, 3.9 and R7)

One reader, one cache and one set of determinism rules, in a new `gob-history` module (or inside `gob-git`, open question Q1).

| Concern | Rule |
|---|---|
| Anchor | Local reports anchor at `HEAD`. Rules run by `frob check` and `grimble check` anchor at `git merge-base HEAD <base>` (base from `[history] base`, default the repo's release branch). The change under review is therefore never inside its own window, and every branch on the same base sees the same window. |
| Window | The last `window` qualifying transactions reachable from the anchor. Default 2,000. It is a transaction count, not a date and not a decay (dispute D2). On this repo 2,000 transactions reach back to about mid-November 2026. |
| Transaction | One ticket id (the `(ticket ULID)` or `~HANDLE` in the subject) when present, else one commit. Never author-day (dispute D4). After grouping, the bulk filter applies to the grouped set. |
| Merges | `--no-merges` over the ancestry of the anchor. Cherry-picks carry the same ticket id, so ticket grouping folds them. Without a ticket id they count twice (Q3). |
| Bulk filter | Drop a transaction touching more than `max_files` files after noise removal (default 40) or more than `max_nodes` nodes (default 10). These are in the range of code-maat `max-changeset-size` 30, Kirbas et al. 30, Ying et al. 100, and Silva et al. MAX_SCATTERING 10 packages. |
| Noise | Drop paths marked generated (the generated-aggregates list: `docs/reference/**`, `crates/frob/embedded/**`, `frob.lock`, `Cargo.lock`, `changelog.d/**`), plus `[history] exclude`. Drop subjects matching `[history] skip_subjects`, default `^ack:` and `^chore\(release\)`. On this repo the release cuts alone created false partners (section 5.3). |
| Renames | Map each historical path to its current path with `git log -M` (fixed similarity 50 percent, git's default), then to a node with the current `owns` globs. Paths with no current owner are dropped. |
| Identity | Author identity is used only by optional author rules, and then through `.mailmap` (`%aE`). |
| Shallow clones | If `git rev-parse --is-shallow-repository` is true and fewer than `window` qualifying transactions are reachable, the rule reports Unresolved (non-required) with reason `history-shallow`. The remedy names `fetch-depth: 0` (actions/checkout defaults to one commit) or `git fetch --shallow-since`. |
| Weighting | Binary: a node counts once per transaction, however many lines changed (dispute D1). |
| Measures | s = transactions touching both; c(A to B) = s / n_A; L = s x N / (n_A x n_B), where N is the window size. All are integers or ratios of integers, printed as counts. |
| Cache | `.frob/cache/history/<digest>.bin`, built (ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM, `gob-git` `history_cache.rs`, `Repo::history_window_cached`). The digest covers the format version, the tool version, the caller's unit digest (the `owns` globs) and every `[history]` knob; the anchor sha is stored inside the file, not in the name, so a new anchor can extend the old entry. The file stores one bitset per transaction over a unit table, plus the bookkeeping below. See "Cache decisions". |
| Performance | Measured here: `git log --no-merges --name-only -n 4000` took 0.9 s, and the whole 30,868-commit history with Python parsing took 9 s. A 2,000-transaction window needs at most a few thousand commits, even in a repo where ledger commits outnumber crate commits. Pair counting is the sum of k squared over transactions, with k capped by `max_nodes`, so microseconds. Budget: cold 2 s, warm 50 ms on a 75-crate workspace with 100k+ commits. This holds because the window bounds the walk, not the history length. |

Cache decisions (built; these close the open questions of the cache row):

- Same anchor: the cache is read and git is not walked. A warm read equals a cold read byte for byte; `history_scale.rs` checks this, and checks a 30-step slide of a small window against uncached reads.
- New anchor: the cache is extended only when that is provably what a cold read gives. The old anchor must be an ancestor of the new one, the range must have no merge commits (so the walk order is the range followed by the old walk), no new commit may rename a path (older paths would then need remapping), no new ticket id or ticketless cherry-pick signature may occur in the old read (it would fold into or remove an older transaction), and the window must not reach the `4 * window` commit read bound (a cold read would see a truncated older transaction). Otherwise the window is rebuilt cold and the note `I-HISTORY-CACHE-REBUILT` says which rule applied. Rebuilding is correct and slower, never wrong.
- The commit read bound stays `4 * window`; the cache records how many commits it read and how deep its window reaches so the last rule above is exact.
- A file that fails its checksum, is malformed, or was written for another configuration is `W-HISTORY-CACHE-CORRUPT`; a file of another format version is `W-HISTORY-CACHE-VERSION`. Both are returned as notes, the window is rebuilt from git and the file rewritten. A cache is never trusted after a failed check, and a failed write is `W-HISTORY-CACHE-WRITE` (the result is right, the next run is cold).
- Stale files of older tool versions are not deleted (the name changes with the version); `.frob/cache` is disposable.
- Units are a bitset of `u64` words over the file's unit table, so any workspace size works; there is no `u128` special case.
- Shallow detection is not cached: it is applied to the cached transactions at read time.
- Callers surface the notes (`frob check` and `grimble check` as warnings); wiring them is the job of the rows that use the substrate.

### 3.1 HIST001 `arch-hidden-cochange`

| Field | Value |
|---|---|
| family, product | HIST, grimble |
| severity, required | Advisory, never required (D5) |
| tier, scope, fix | universal, repo, manual |
| polarity, must_measure | Pn (max-type threshold), false |
| evidence | statistical. It supports a briefing line and an `accept`, never a claim verdict. |
| inputs | the history substrate; model nodes and their `owns` globs; model flows and `depends on` relations; the code edge graph SYS013 already uses |

Algorithm: for every node pair (A, B) with n_A, n_B >= 20, compute s, c and L over the window. The pair is reported when all of these hold:

- s >= 10
- max(c(A to B), c(B to A)) >= 0.30
- L >= 2.0
- no path of flows, `depends on` relations or code edges from either node to the other, direct or transitive (Q7)
  - a direct code edge without a flow is already SYS013
  - co-change along a transitive path is ripple, which `--cochange` reports but HIST001 does not
- neither node's `owns` globs lie inside the other's directories (the test-node case of section 5.6)

The message prints the counts, for example: "`frob-check` and `gob-product` changed together in 24 of 74 transactions of `gob-product` (32 percent; 3.8 times chance) and the model declares no relation between them." It lists the last five shared transactions, so a reader can check them with one `git show`.

Thresholds:

- s >= 10 sits between ROSE's support 3 and Ying et al.'s 10 to 20. At a 2,000-transaction window, 3 shared changes are 0.15 percent and too easy to hit by coincidence.
- c >= 0.30 is code-maat's `min-coupling` default.
- L >= 2.0 removes hub artifacts. In section 5.2 the pairs whose co-change a hub explains sit near 1: `frob`/`gob-dev` 1.15 with no edge, `frob`/`frob-land` 1.16 and `frob`/`grimble` 1.22 with edges. The five strongest declared pairs sit at 1.8 to 4.6.
- n >= 20 follows from section 5.5: nodes seen 3 to 7 times produce most of R7's noise.

False positives and their `accept` reasons:

- A generator and its subject, when no path is declared: `accept HIST001 for "gob_tools~grimble_ci" because="cargo dev gen tabulates grimble-ci verbs"`. On this repo a path exists, so the pair is ripple.
- Shared lock or manifest churn that escaped the noise list.
- A tangled sweep, such as a lint campaign across many small crates: `frob-ack`/`grimble` in 5.8.

On this repo, at the defaults, HIST001 reports two crate pairs (5.8).

The durable fix is a model edit. Declare the relation (a `flow ... reads` or `depends on`), or remove the hidden coupling: move the shared knowledge into one owner, or add a shared constant both sides import, which turns hidden coupling into a SYS013-visible edge.

### 3.2 HIST002 `arch-cochange-against-claim`

| Field | Value |
|---|---|
| family, product | HIST, grimble |
| severity, required | Advisory, never required |
| tier, scope, fix | universal, repo, manual |
| polarity, must_measure | Pn, false |
| evidence | statistical. It never refutes the claim, which stays judged by CLAIM001 on code. |
| inputs | as HIST001, plus claims `never A depends on B`, `never A flows to B`, `only via` |

Algorithm: the pairs under a negative claim, using the HIST001 measures with L >= 1.5. The looser lift is justified because the model has already asserted independence, so even moderate excess co-change contradicts the intent.

Message: "The claim `grimble_does_not_need_frob` says `never grimble depends on frob`, yet the two changed together in S transactions (L times chance). The code respects the claim; the changes do not. Look for knowledge both sides encode."

On this repo the two `never ... depends on frob` claims are consistent with history (lift 0.41 for both, section 5.6), so HIST002 is silent, which is correct. The false positive is a mirrored change from a shared external spec. Accept with the spec named.

### 3.3 HIST003 `arch-shotgun-surgery`

| Field | Value |
|---|---|
| family, product | HIST, grimble |
| severity, required | Advisory, never required |
| polarity | Pn |
| inputs | history substrate, nodes |

Algorithm: for node A, count the partners B where the pair passes the HIST001 measure test (s >= 10, c(A to B) >= 0.30, L >= 2.0), whether or not a flow is declared. Report A when K >= 4. The message lists the partners with their confidences.

Thresholds: Mo et al. (TSE extension) use 4 for their crossing pattern. Palomba et al. flag a method that co-changes with methods in more than 3 classes.

On this repo, at the defaults (ticket grouping, 2,000 transactions), it reports three small crates (5.8):

- `frob-ack`: 5 partners.
- `gob-product`: 4 partners, the Product trait every binary instantiates.
- `gob-lock`: 4 partners.

`frob-ack` is the crate whose ack paths the owner has already decided to consolidate onto one approval path ([independent-approval.md](../grimble/independent-approval.md) section 12). Per-commit grouping over the full history finds at most 3, so it is silent there.

False positives:

- A prelude or facade node that every feature touches by design.
- Declared fan-out of a diagnostics node, such as lithos `regolith.diag`, which has declared flows to about 27 nodes. Section 4 explains why declaration does not excuse it, and the `accept` reason should say so.

### 3.4 HIST004 `arch-bug-hotspot`

| Field | Value |
|---|---|
| family, product | HIST, frob |
| severity, required | Advisory, never required; off by default |
| polarity | Pn |
| inputs | history substrate, with transaction subjects |

Algorithm: a transaction is a fix when its subject type is `fix` per Conventional Commits 1.0.0, with the scope excluded by `[history] fix_scopes_ignored`, default `ci`, `tests`, `lint`, `clippy` and `fmt`. For each node with n >= 30, the fix share is f = fixes / n. Report when f >= 1.5 times the workspace median.

Thresholds: relative to the median, because the absolute fix share varies by team habit (median 0.38 here). Google's deployment of a fix-density predictor (Lewis et al., ICSE 2013) found "no identifiable change in developer behavior". Its lessons (obvious reasoning, actionable output, bias toward recent files) are why this rule is a ranked Advisory with counts in the message, and off by default.

On this repo the highest share is `frob-land` at 0.50, 1.3 times the median, so it is silent.

Determinism class C: the rule depends on commit-subject conventions. A repo without them gets Unresolved (`history-no-convention`) if fewer than 20 percent of subjects parse.

### 3.5 DUP007 `arch-clone-changed-alone`

| Field | Value |
|---|---|
| family, product | DUP, grimble |
| severity, required | Warn; may become required after backtest |
| tier, scope, fix | universal, changed files, manual |
| polarity, must_measure | P+, false |
| evidence | exact: a function of the diff and the clone index |
| inputs | the DUP005 clone index at the base; the diff of the change under review |

Algorithm: for each unit whose body changed in the diff and that belongs to a DUP002 or DUP005 clone class at the base, report it when no sibling's body changed in the same diff or in the same ticket. This reads no history window, only base versus head. The message lists the siblings and their paths.

Threshold: presence. Juergens et al. found that 52 percent of clone groups had inconsistencies, 28 percent of those unintentional, and "about every second to third unintentional change to a clone leads to a fault".

False positive: deliberate divergence. Accept with the reason, or, better, break the clone so DUP no longer sees a class.

Why it may gate: it is a deterministic function of the change, and the developer can fix it in the same change.

### 3.6 STAB001 `arch-unstable-dependency`

| Field | Value |
|---|---|
| family, product | STAB, grimble |
| severity, required | Advisory first; Warn after backtest |
| tier, scope, fix | universal, repo, manual |
| polarity | Pn |
| inputs | the crate graph (`cargo metadata` normal dependencies, not dev or build dependencies); at node level, model `depends on` |

Algorithm: compute Ca, Ce and I = Ce/(Ca+Ce) per crate (Martin; NDepend and Sonargraph ship the same I). For each edge A to B, report it when I(B) > I(A) + delta, with delta = max(0.10, 1/(Ca(A)+Ce(A))).

The threshold: Martin and the tools give none for this comparison. This delta makes a finding survive the removal of any single edge of the dependent, so one added import cannot flip it on or off.

On this repo, 13 of 608 normal edges break SDP at delta 0, with gaps from 0.00 to 0.15. At the proposed delta one remains: `gob-trust` (I 0.33, Ca 8, Ce 4) depending on `gob-cli` (I 0.48). It is worth a look, because a trust crate depending on a CLI crate is surprising.

Two edges fall just short:

- `gob-cache` to `gob-trust`: gap 0.098 against delta 0.10.
- `frob-metrics` to `frob-pm`: gap 0.10, but delta is 0.25 because `frob-metrics` has only 4 edges.

Optional history corroboration: print B's change count in the window next to A's, but never require it. It is deterministic and cheap, but it would make the rule depend on history.

### 3.7 COH005 `arch-feature-envy`

| Field | Value |
|---|---|
| family, product | COH, grimble |
| severity, required | Advisory first |
| tier, scope, fix | universal, changed files first, then repo; manual |
| polarity | Pn |
| inputs | gob-symbols references per unit: calls, field reads and writes, and method receivers, each resolved to an owning module |

Algorithm (Lanza and Marinescu, adapted to call sites and field accesses):

- ATFD = foreign items accessed.
- LAA = own-module accesses over all accesses.
- FDP = distinct foreign modules accessed.

Report when ATFD > 5, LAA < 1/3 and FDP <= 5. These are the PMD GodClassRule FEW of 5 and the book's "one third". The message names the module the unit envies most and suggests moving it there.

Exclusions:

- units marked `frob:shell` or dispatcher
- impls of foreign traits (`From`, `Display`, serde)
- test code
- units with fewer than 6 accesses

Unresolved callees count toward the upper bound only. This follows the P-rule rule of universal-model.md 4.2: a maybe-edge cannot be the sole basis of a finding.

False positive: mapper and adapter units. The remedy is to accept them or mark them as shell.

### 3.8 `frob refactor list --hotspots` (a report, not a rule)

This ranks files by (transactions in window) x (non-blank lines, or NEAT005 cognitive complexity where bound). It prints the top 20 and the share of the total held by the top 5 percent.

It takes the role M47 left for I37, an ordering aid. It orders `frob refactor` suggestions and backtest reports, and it never emits a finding.

Evidence on this repo since 2026-10-01: 70 percent of commits x lines sits in the top 5 percent of 2,934 touched `.rs` files. `grimble-bind/src/caps.rs` alone has 179 transactions x 6,888 lines.

### 3.9 The R7 report and the J15 briefing line on the substrate

`frob refactor list --cochange` switches to the substrate defaults of 3.0 and HIST001's measures. It prints s, c and L, and keeps `--threshold` as the confidence floor for compatibility. The J15 partner line (M58: briefing only) is then computed at `frob work`: partners B with c(A to B) >= 0.5 and s >= 10 for the nodes the ticket scope names.

## 4. How co-change plugs into the grimble model

A node's history is the union of transactions touching a path its `owns` globs cover. The model then gives a co-change pair a meaning:

| Model says about A, B | History says | Meaning | Rule |
|---|---|---|---|
| a flow or `depends on` | co-change high | expected; interface churn | none (STAB001 may apply) |
| a flow or `depends on` | co-change near zero | a stable interface, which is good | none: explicitly not a smell |
| nothing, and no code edge | co-change high | hidden dependency (modularity violation in the sense of Wong et al.; "implicit cross-module dependency" in Mo et al.) | HIST001 |
| nothing, but a code edge | any | already SYS013 | none |
| `never A depends on B` or `never A flows to B` | co-change high | the code obeys the claim but the knowledge does not | HIST002 |
| A related or not to many | A co-changes with 4 or more | shotgun surgery | HIST003 |

Granularity matters:

- frob's own model has 6 code nodes, each a whole product (crunk, frob, gob, grimble, gob_tools, gob_tests). Every pair except gob and gob_tests has lift below 1, because most transactions stay inside one product.
- At crate granularity the same history shows the real structure (section 5.2).
- Rules therefore run on the finest nodes the model declares. The rollup to parents is a report.

**lithos as the motivating case.** The lithos model (`design/model.grmb` of github.com/lognd/lithos; a local copy was read for this page) has:

- 33 nodes with `attr layer` 0 to 8
- 201 flows, one per edge of the crate-graph fence (spec 14.2.2)
- 144 layer claims, one `noflow A -> Y` for every minimal pair with layer(A) >= layer(Y)

The claims are still in the pre-v1 spelling that grimble now refuses with MDL000 naming `never A flows to B`. The file was bootstrapped by `tools/arch_to_grmb.py` from the fence. Three consequences:

1. **HIST001 will be nearly silent by construction.** The flows are the Cargo graph, so, as with frob's 92 of 93, almost every co-changing pair already has a flow. That is fine; silence is the right answer.
2. **HIST002 is the valuable one.** The 144 layer claims are checked against imports by CLAIM001 and `layer_lint.py`. Neither sees a layer-0 record format re-encoded by hand in a layer-8 consumer, so changing one forces changing the other. Co-change across a claim pair is the only mechanical signal for that.
3. **HIST003 separates declared fan-out from change fan-out.** `regolith.diag` declares flows to about 27 nodes. If diag's changes rarely co-change with them, diag is a stable utility. If they do, every diagnostic change is shotgun surgery, whatever the model declares.

Results of running this on a lithos clone (T7) are in [lithos-cochange-experiment.md](lithos-cochange-experiment.md): all three rules were silent on a three-week, 1,111-transaction history, for lack of nodes with enough transactions rather than for lack of coupling.

## 5. Sanity experiment on this repository

Script: `cochange.py` in the session scratchpad, read-only, about 150 lines of Python over `git log --no-merges --no-renames --name-only`. Units are `crates/NAME`. The Cargo edges are parsed from `crates/*/Cargo.toml`.

Filters:

- subjects starting with `ack:` or `chore(release)`
- transactions over 40 files after noise removal
- noise paths: `changelog.d/`, `docs/reference/`, `crates/frob/embedded/`, `notes/`, `frob.lock`, `frob.reviews`, `Cargo.lock`, the baselines and `CHANGELOG.md`

### 5.1 The population

| Count | Value |
|---|---|
| non-merge commits | 30,868 |
| touching no crate (mostly ticket-ledger commits: `chore(tickets)` 8,946, `tickets(update)` 2,494, ...) | 25,708 |
| dropped `ack:` / release cut / bulk | 346 / 58 / 159 |
| transactions (per commit) | 4,597 |
| transactions (per ticket id) | 4,259 |
| transactions touching 1 crate / 2 / 3 / 4 or more | 2,798 / 976 / 414 / 409 |

History in a frob repo is dominated by ledger commits. Any tool that takes the last N commits (R7 does) must count qualifying transactions instead.

### 5.2 Co-change recovers the dependency graph

Of the 93 crate pairs with support >= 20, 92 have a direct Cargo edge (normal, dev or build) in one direction. The base rate is 672 of 2,775 pairs (24.2 percent). The top pairs by support:

| Pair | s | n_A, n_B | c(A to B), c(B to A) | L | Cargo edge |
|---|---|---|---|---|---|
| frob, frob-check | 126 | 804, 396 | 0.16, 0.32 | 1.82 | yes |
| grimble, grimble-bind | 124 | 380, 500 | 0.33, 0.25 | 3.00 | yes |
| grimble-bind, grimble-model | 115 | 500, 279 | 0.23, 0.41 | 3.79 | yes |
| frob, frob-ledger | 101 | 804, 278 | 0.13, 0.36 | 2.08 | yes |
| frob-check, gob-check | 99 | 396, 251 | 0.25, 0.39 | 4.58 | yes |

By lift, the tightest pairs are smaller families: `gob-ir`/`gob-packs` (L 13.5, s 28), `crunk-layout`/`crunk-rules` (9.5), `crunk-check`/`crunk-spec` (9.0), all with edges.

`frob`/`gob-dev` has s 66 but L 1.15 and no edge: a hub coincidence. Confidence alone (0.20 from gob-dev's side) would not flag it, but lift names it as chance.

Shotgun surgery at crate level over the full history per commit: the most partners passing (s >= 20, c >= 0.3, L >= 1.5) is 3 (`gob-product`). None reaches K = 4 there. At the proposed defaults three crates do (5.8).

### 5.3 What the exceptions reveal

| Grouping | Pair | s | c | L | Reading |
|---|---|---|---|---|---|
| commit | `frob-check`, `gob-product` | 24 | 0.32 from gob-product | 3.76 | There is no Cargo path in either direction. The shared transactions are the adoption gap detectors: ADOPT002, 005, 006, 008, 009 and 010 landed across both crates (2e706326a57, ceb80614d37, 904d36818f0, 509442d7a9f). It is a candidate for knowledge encoded twice (adoption levels or rule lists known to both), not investigated further here. Before the release-subject filter, the release cuts (09efbd56063, f48930782bd, ...) also counted, which is why that filter exists. |
| ticket | `gob-dev`, `grimble-ci` | 25 | 0.32 from grimble-ci | 4.59 | `cargo dev` tabulates grimble-ci's verbs (79cae24b708 "verb tables and profile scenarios follow rule word list/show"). There is no direct edge, but gob-dev reaches grimble-ci transitively. Under Q7 it is ripple, not HIST001. It is also the generator class that section 3.1 accepts when no path exists. |
| since 2026-11-01 | none | | | | 2,599 transactions; the two pairs above fall below support 20 |

### 5.4 Hotspots, fix density and test co-change

- **Hotspots** (commits since 2026-10-01 x non-blank lines):

  | File | Commits | Lines |
  |---|---|---|
  | `grimble-bind/src/caps.rs` | 179 | 6,888 |
  | `frob-land/src/land.rs` | 121 | 3,092 |
  | `grimble-model/src/check.rs` | 89 | 3,643 |
  | `frob-evidence/src/provider.rs` | 81 | 3,937 |
  | `gob-symbols/src/rust.rs` | 48 | 4,977 |

  The top 5 percent of files hold 70 percent of the product, the concentration Tornhill describes.
- **Fix density**: the median share of `fix` subjects across crates with at least 100 transactions is 0.38, and the range is narrow (frob-land 0.50, frob-evidence 0.45, grimble-bind 0.43). This repo uses `fix` for CI and lint repairs too. This is why HIST004 is relative and off by default.
- **Test co-change**: the median share of source-touching commits that also touch a test file is 0.37, with gob-check 0.08 and gob-languages 0.00. Rust inline test modules make this proxy wrong, so the test is rejected (2.1).

### 5.5 The existing R7 report, emulated

The emulation uses R7's logic: last 300 non-merge commits, percent over the less-changed crate, threshold 60, minimum 3. Of the 300 commits, 175 touch a crate. It lists **142 pairs**, for example `frob-pm`/`gob-directives` at 100 percent on 4 commits and `crunk-check`/`frob-pm` at 100 percent on 3.

With the 3.0 defaults and HIST001's measures, the same report lists 45 pairs (5.8). Those 45 are the structure of the workspace, each with its counts, and only 2 have no path.

### 5.6 Node level against frob's own model claims

Nodes are mapped through `design/model.grmb` `owns` globs, per commit, over 4,597 transactions:

| Pair | s | c | L | Model |
|---|---|---|---|---|
| frob, grimble | 235 | 0.12, 0.18 | 0.41 | claim `never grimble depends on frob` |
| crunk, frob | 121 | 0.18, 0.06 | 0.41 | claim `never crunk depends on frob` |
| gob, gob_tests | 150 | 0.09, 0.82 | 2.35 | no flow between them |

The claims hold in history too, so HIST002 is silent. The gob and gob_tests pair would fire HIST001. gob_tests owns `crates/gob-product/tests/**` inside a gob crate, so it is co-location, not coupling, and the containment exclusion in 3.1 exists for it.

### 5.8 The proposed defaults, applied

This applies 3.0 and 3.1 to crate nodes: ticket grouping, window 2,000, `max_nodes` 10, s >= 10, c >= 0.30, L >= 2.0 and n >= 20. "Path" means a Cargo path, direct or transitive, in either direction, with dev and build dependencies included.

| Setting | Pairs passing the measures | Without a direct edge | Without any path (HIST001) |
|---|---|---|---|
| ticket, last 2,000 | 45 | 4 | 2: `frob-check`/`gob-product` (s 19, c 0.39, L 4.9); `frob-ack`/`grimble` (s 10, c 0.38, L 3.0) |
| ticket, full history (4,238) | 33 | 2 | 1: `frob-check`/`gob-product` |
| commit, last 2,000 | 28 | 1 | 0 |
| commit, full history (4,571) | 25 | 0 | 0 |

The two pairs without a direct edge but with a path are ripple:

- `gob-dev`/`grimble-ci`: gob-dev reaches grimble-ci.
- `gob-packs`/`grimble-bind`: capability detectors in `grimble-bind/src/caps.rs` and pack atoms.

Of the two HIST001 findings, `frob-check`/`gob-product` is the adoption pair of 5.3. `frob-ack`/`grimble` is a false positive of the tangled-sweep kind: its shared transactions include "split COH004 mixed-vocabulary fns in gob-cli, gob-plan, gob-exec and small crates" and "clear the first Windows CI test round", and it sits exactly at s = 10.

HIST003 partners, with s, c and L as printed:

| Node | n | Partners (s, c, L) |
|---|---|---|
| `frob-ack` | 26 | frob (17, 0.65, 3.3), frob-check (14, 0.54, 6.8), gob-check (11, 0.42, 13.0), grimble (10, 0.38, 3.0), gob-lock (10, 0.38, 32.1) |
| `gob-product` | 49 | frob (29, 0.59, 3.0), grimble (27, 0.55, 4.2), frob-check (19, 0.39, 4.9), crunk (16, 0.33, 4.7) |
| `gob-lock` | 24 | grimble-bind (16, 0.67, 4.3), frob (12, 0.50, 2.6), grimble (12, 0.50, 3.8), frob-ack (10, 0.42, 32.1) |

Each is a small crate whose change drags the products along. For `gob-product` that is by design (a trait every product implements), and the `accept` reason should say so. For `frob-ack` it matches a consolidation the owner has already ordered.

### 5.9 What this shows and does not show

It shows four things:

- the signal is not noise (98.9 percent precision against Cargo edges at support 20);
- exceptions are rare and interpretable;
- filters for release and ack commits matter;
- ticket grouping adds a little recall.

It does not show defect prediction. The evidence there is mixed:

- D'Ambros et al. found change coupling correlates with defects but adds "only slightly" over change counts.
- Kirbas et al. found significant correlation in 59 percent of modules at one company.

So the rules are framed as design-review prompts, not bug predictors.

## 6. Disputes

For each choice, two subagents argued opposite sides as advocates, with no tools, each ending with a STRONGEST line. The decision and the losing side's best point follow.

### D1 Weighting: binary commit count against line churn

- **Binary:** coupling is defined over change events (ROSE, code-maat). A count is bounded per commit, verifiable with `git log`, and free of formatter and rename-detection noise. `--name-only` is also cheaper than `--numstat`.
- **Churn:** a one-line version bump and a 300-line co-edit should not weigh the same. Herzig and Zeller (tangling) and Kawrykow and Robillard (up to 15.5 percent non-essential method updates) show that membership is noisy.
- **Decided: binary.** The noise the churn side names is better removed by the filters of 3.0 (release and ack subjects, generated paths, bulk). The experiment shows those filters fixed the only observed distortion, the release cuts. Churn weighting would also make "s" non-integral and harder to put in an `accept` reason.
- **Losing side's best point, kept:** when 92 of 93 strong pairs are declared dependencies, size could help separate real hidden coupling from housekeeping. Q4 keeps a churn-weighted s as a printed secondary column, if backtests show it helps.

### D2 Window: fixed transaction count against full history with decay

- **Fixed:** a count window makes the sample size constant, so thresholds mean the same in every repo and month, and the window is a pure function of the DAG.
- **Decay:** a hard window deletes thinly supported real evidence. The experiment's one pair disappeared in the 2-month window. A cliff also makes findings flap when a commit ages out.
- **Decided: fixed count, 2,000 transactions, anchored at the merge-base.** The anchor removes run-to-run flapping, because the window moves only when the base moves. D'Ambros et al. tested decay-weighted coupling (LWSOC, EWSOC) and found the decay variants did not help. A 2,000 window here covers about 6 weeks of crate work. The ADOPT pair that the commit-grouped two-month run lost at support 20 is found at the rules' support 10 in that window (s 19, section 5.8).
- **Losing side's best point, kept:** evidence older than the window is lost. `frob refactor list --cochange --window all` exists for a human who wants it, never for a rule.

### D3 Interest measure: support plus confidence against lift

- **Confidence:** a developer can verify "in 53 percent of changes to frob-pm, frob changed too" with one `git log`. Lift explodes for rare nodes and shifts when unrelated commits change N.
- **Lift:** confidence cannot tell a hub in 17 percent of all transactions from a real partner. Lift divides the hub out: it flags `gob-ir`/`gob-packs` (13.5) and rejects `frob`/`gob-dev` (1.15).
- **Decided: all three, with lift as the guard.** A finding needs s >= 10, c >= 0.30 and L >= 2.0. The messages print counts and confidence, not lift alone.
  - The lift side wins the core point: the experiment's only no-edge pair in the top by support was a hub coincidence that confidence could not reject without also rejecting `gob-ir`/`gob-packs`.
  - The confidence side's objection that N shifts lift does not apply once the window is a fixed count (D2), because N is then constant.
  - Wessel et al. (SBES 2017) found thresholds must be tuned per project, which argues for measured defaults plus knobs, not for one measure.
- **Losing side's best point, kept:** explainability. Every message leads with "in S of n_A changes".

### D4 Transaction: one commit against one logical change

- **Per commit:** the commit is the only unit git records. Ticket ids are a repo convention. Author-day merges parallel agents' work under one identity.
- **Logical change:** the ticket id is the author's own declaration of one intended change. ROSE rebuilt transactions for the same reason, and the ticket grouping found the generator pair.
- **Decided: ticket id when present, else commit; never author-day.** Ticket ids are in the commit text, so the grouping is still reproducible from git alone. frob writes them by construction, and ticket grouping also folds cherry-picks (Q3). The per-commit side's point about author-day decides that fallback: with 98.5 percent of commits under one identity, author-day would be one transaction per day.
- **Losing side's best point, kept:** a ticket can gather follow-ups over days (fix, regen, rename) that inflate co-occurrence. The bulk filter applies after grouping, and `[history] group = "commit"` is a knob for repos whose tickets are epics.

### D5 May history rules gate CI?

- **Yes:** with the window pinned at the merge-base and shallow history reported as Unresolved, a history rule is as deterministic as any other required rule. Advisory-only findings decay because nobody is forced to look.
- **No:** a gate should be a function of the change under review. A history finding is a function of other people's past commits and the runner's fetch depth. A developer cannot fix a statistical pattern in one change, so `accept` becomes a rubber stamp.
- **Decided: no.** HIST001 to HIST004 are Advisory and never required. A shallow clone gives a non-required Unresolved, with the fetch-depth remedy. Reasons:
  - The pinning argument answers the determinism objection but not the responsibility one. The finding predates the change, and the anchor at the merge-base (3.0) makes that explicit: the change is not even in the window.
  - Decision M58 already placed the J15 co-change line in the briefing for the same reason.
  - "Unknown fails closed" governs capability unknowns in required rules. It does not oblige a statistical rule to be required.
- **What gates instead:** rules that are functions of the change, DUP007 (a clone changed alone in this diff) and STAB001 (a dependency added in this diff that breaks SDP).
- **Losing side's best point, kept:** Advisory decays. Findings therefore go where the agent looks: the `frob work` briefing for the ticket's nodes, and `frob next` when an unaccepted HIST finding names a node the ticket touches.

## 7. Readability polls

Fresh Haiku agents, no tools. Forward: guess the meaning from the name. Backward: name the meaning.

Forward round 1: 12 names, 5 agents. A guess is counted correct when it names the intended meaning and, for history rules, says or implies history.

| Name | Correct | Notes |
|---|---|---|
| arch-hidden-cochange | 5/5 | "change together ... no declared dependency" |
| arch-cochange-breaks-never | 5/5 | |
| arch-cochange-against-claim | 5/5 | two read it as a generic claim, which is also correct |
| arch-shotgun-change | 5/5 | read as "one change scatters edits" |
| arch-cochange-fanout | 5/5 | exact |
| arch-clone-changed-alone | 5/5 | exact |
| arch-unstable-dependency | 5/5 | all named the stability direction |
| arch-feature-envy | 5/5 | |
| arch-fix-dense | 5/5 | |
| hotspot (flag) | 5/5 | "change frequency weighted by complexity" |
| CHG (prefix) | 4/5 | one read it as "files that change too often" |
| HIST (prefix) | 5/5 | |

Backward: 10 meanings, 5 agents.

| Meaning | Tally |
|---|---|
| co-change, no declared relation | arch-hidden-coupling 5 |
| co-change against a never claim | arch-forbidden-coupling 5 |
| one node co-changes with many | arch-shotgun-surgery 3, arch-shotgun-change 2 |
| clone edited, copies not | arch-clone-drift 3, arch-duplicate-drift 1, arch-stale-clone 1 |
| depends on a less stable node | arch-unstable-dependency 5 |
| calls another module more than its own | arch-feature-envy 5 |
| high share of bug-fix commits | arch-bug-hotspot 5 |
| churn x complexity ranking flag | --hotspots 5 |
| family prefix | HIST 5 |
| config section | history 5 |

Forward round 2: the backward winners not yet tested, 5 agents, each also asked which input the rule reads.

| Name | Correct | Reads history? |
|---|---|---|
| arch-hidden-coupling | 0/5 as intended | 0/5: all read a source-level undeclared dependency, which is SYS013's meaning |
| arch-forbidden-coupling | 0/5 as intended | 0/5: all read a source dependency breaking a never claim, which is CLAIM001's meaning |
| arch-shotgun-surgery | 5/5 | 5/5 |
| arch-clone-drift | 5/5 "copies diverged" | 2/5 (3 said source only) |
| arch-bug-hotspot | 5/5 | 5/5 |
| arch-hidden-cochange | 5/5 | 5/5 |

Decisions:

- **`arch-hidden-cochange` over `arch-hidden-coupling`.** The backward favourite collides with SYS013 in every forward reading. The word "cochange" carries the history.
- **`arch-cochange-against-claim` over `arch-forbidden-coupling`**, for the same collision with CLAIM001. It is also chosen over `...-breaks-never` because it also covers `only via`.
- **`arch-shotgun-surgery`:** the backward majority and Fowler's term, 5/5 forward.
- **`arch-clone-changed-alone` over `arch-clone-drift`.** Drift reads as a state that a static scan could find. The rule is an event in one diff, and "changed-alone" was 5/5 exact.
- **`arch-bug-hotspot` over `arch-fix-dense`.** Both were 5/5 forward, and it was the backward unanimous choice. It did not collide with `--hotspots` in any reading.
- **`HIST` family and `[history]` config section:** unanimous.
- **`arch-unstable-dependency` and `arch-feature-envy`:** unanimous both ways.

## 8. Implementation plan

Ticket-sized; none is started.

| # | Ticket | Size | Depends on | Done when |
|---|---|---|---|---|
| T1 | History substrate (3.0): reader, filters, ticket grouping, rename map, shallow detection, bitset cache, `[history]` config with knobs `window`, `base`, `group`, `max_files`, `max_nodes`, `exclude`, `skip_subjects`, `fix_scopes_ignored` | M | gob-git | fixture repos: bulk, release, rename, cherry-pick, shallow; same output cold and warm; 100k-commit synthetic repo under 2 s cold |
| T2 | R7 on the substrate (3.9): `--cochange` prints s, c, L and a ripple column with the new defaults; `--window all` | S | T1 | this repo lists the 45 pairs of 5.8 instead of the 142 of 5.5 |
| T3 | HIST001 and HIST002 in grimble, node mapping through `owns`, containment exclusion, rule pages with mdtest fixtures | M | T1 | fixture model with a hidden pair, a claim pair and a test-node pair; `frob explain HIST001` and tutorial breadcrumbs (agent discoverability) |
| T4 | HIST003 | S | T3 | fixture with a 4-partner node |
| T5 | DUP007 on the DUP005 index, diff scope, same-ticket siblings | M | DUP005 | a backtest over the last 500 tickets reports the count and a sample; the owner decides required (first run: [dup007-backtest.md](dup007-backtest.md)) |
| T6 | STAB001 from `cargo metadata`, and node level from the model | S | none | the `gob-trust` to `gob-cli` edge of 3.6 is reported on this repo; the rule page explains delta |
| T7 | Run the experiment on lithos (clone read-only; node map from its model); record HIST001 to HIST003 predictions against section 4 | S | T1 or the script | a short results note |
| T8 | COH005 on gob-symbols access facts | M | gob-symbols field-access facts (check they exist first) | backtest precision on 50 sampled findings, judged by a reviewer agent |
| T9 | `frob refactor list --hotspots` (3.8) | S | T1 | top 20 with the concentration line |
| T10 | HIST004, off by default | S | T1 | silent on this repo; fires on a fixture |
| T11 | J15 briefing line at `frob work` (3.9) | S | T1, T3 | the briefing names partners for the ticket's nodes |

Order: T1, T2, T6 first (cheap, and they show value on this repo), then T3, T5, T4, T7, T9, T8, T10, T11.

## 9. Open questions (recommended answers)

- **Q1. Where does the substrate live?** Recommend a module in gob-git. It is git-only, and frob and grimble both need it. A new crate is not worth one more node.
- **Q2. Node or crate granularity when the model is coarse?** Recommend running at the finest declared nodes. Where a node owns several crates, also run at crate level and report through the owning node. frob's own model shows coarse nodes hide everything (lift below 1).
- **Q3. Cherry-picks without ticket ids** count twice. Recommend deduplicating by `git patch-id --stable` only when `group = "commit"`. It costs one diff per commit, so measure first.
- **Q4. Churn as a secondary column?** Recommend printing `--numstat` churn beside s in `--cochange` only if T2's backtest shows a case it separates. Otherwise drop it.
- **Q5. Should HIST001 consider the ledger's per-ticket symbol attribution** (J15's "cleaner than commits") instead of file paths? Recommend yes when the ledger exposes hunks by symbol; it would enable divergent change (2.1).
- **Q6. Is STAB001 at delta 0.10 too quiet?** It gives one finding on 608 edges. Recommend keeping it and revisiting after the owner reviews `gob-trust` to `gob-cli` and the two near misses.
- **Q7. Should a transitive path count as declared for HIST001?** Recommend yes (3.1). Co-change along a path is ripple (Hassan and Holt's change propagation), which is interface churn, not hidden coupling. `--cochange` prints those pairs with a `ripple` column instead.

## 10. Sources

Read: the research subagents fetched the URL in this session. "Metadata" means only an abstract or listing page was read. UNVERIFIED means not read.

| Work | Authors, year, venue | URL read | Used for |
|---|---|---|---|
| Detection of logical coupling based on product release history | Harald C. Gall, Karin Hajek, Mehdi Jazayeri, 1998, ICSM | https://plg.uwaterloo.ca/~migod/846/papers/gall-coupling.pdf | origin of logical coupling; release-level change sequences; 20-release telecom system; no numeric threshold |
| Mining version histories to guide software changes (ROSE) | Thomas Zimmermann, Peter Weissgerber, Stephan Diehl, Andreas Zeller, 2004, ICSE | https://www.st.uni-trier.de/diehl/pubs/icse04.pdf | support and confidence definitions; 200 s sliding window; support 3 / confidence 0.5 example, 0.9 / 3 for error prevention; 8 projects incl. Eclipse, GCC, PostgreSQL, Python; precision 26 percent, recall 15 percent |
| Predicting source code changes by mining change history | Annie T.T. Ying, Gail C. Murphy, Raymond Ng, Mark C. Chu-Carroll, 2004, IEEE TSE 30(9) | https://www.eecs.yorku.ca/course_archive/2009-10/W/6431/Murphy.pdf | 3-minute change sets; transactions over 100 files dropped; min_support 10 to 20; Mozilla and Eclipse |
| Predicting faults using the complexity of code changes | Ahmed E. Hassan, 2009, ICSE | https://sailresearch.github.io/sail-website/data/pdfs/ICSE2009_PredictingFaultsUsingTheComplexityOfCodeChanges.pdf | change entropy; 6 systems incl. FreeBSD, PostgreSQL, KDE |
| Predicting change propagation in software systems | Ahmed E. Hassan, Richard C. Holt, 2004, ICSM | https://bibtex.github.io/ICSM-2004-HassanH.html (metadata) | cited only as existing; results UNVERIFIED |
| On the relationship between change coupling and software defects | Marco D'Ambros, Michele Lanza, Romain Robbes, 2009, WCRE | authors' slides: https://www.slideshare.net/marcodambros/on-the-relationship-between-change-coupling-and-software-defects (paper UNVERIFIED) | NOCC, SOC, decay variants did not help; ArgoUML, Eclipse JDT, Mylyn |
| Use of relative code churn measures to predict system defect density | Nachiappan Nagappan, Thomas Ball, 2005, ICSE | https://www.st.cs.uni-saarland.de/edu/recommendation-systems/papers/ICSE05Churn.pdf | relative churn M1 to M8; Windows Server 2003; 89.0 percent classification (in-sample) |
| Detecting bad smells in source code using change history information (HIST); Mining version histories for detecting code smells | Fabio Palomba, Gabriele Bavota, Massimiliano Di Penta, Rocco Oliveto, Andrea De Lucia, Denys Poshyvanyk, ASE 2013; IEEE TSE 2015 | https://people.lu.usi.ch/bavotg/papers/ase2013.pdf ; https://www.iris.unisa.it/bitstream/11386/4590057/4/J1.pdf | history-based Divergent Change, Shotgun Surgery (more than 3 classes), Blob, Feature Envy; support 0.008 and confidence 0.70 calibrated on Xerces (the mapping of thresholds to rules is inferred from table order) |
| Your Code as a Crime Scene, 2nd ed. | Adam Tornhill, Pragmatic Bookshelf, 2024 (first edition: the publisher page says 2014; 2015 is also cited) | https://pragprog.com/titles/atcrime2/your-code-as-a-crime-scene-second-edition/ | hotspots, temporal coupling |
| code-maat | Adam Tornhill | https://github.com/adamtornhill/code-maat ; https://raw.githubusercontent.com/adamtornhill/code-maat/master/src/code_maat/analysis/logical_coupling.clj | defaults min-revs 5, min-shared-revs 5, min-coupling 30, max-coupling 100, max-changeset-size 30; degree = shared over average revisions |
| CodeScene temporal coupling; hotspots | CodeScene docs | https://docs.enterprise.codescene.io/versions/3.1.0/guides/technical/temporal-coupling.html ; https://codescene.io/docs/guides/technical/hotspots.html | coupling by commit, author period or ticket; "coupling does not prove a dependency" |
| Co-change clusters | Luciana Lourdes Silva, Marco Tulio Valente, Marcelo de A. Maia, 2015, Trans. AOSD XII (Springer) | https://homepages.dcc.ufmg.br/~mtov/pub/2015_taosd.pdf | MAX_SCATTERING 10 packages; focus and spread against packages |
| The relationship between evolutionary coupling and defects in large industrial software | Serkan Kirbas, Bora Caglayan, Tracy Hall, Steve Counsell, David Bowes, Alper Sen, Ayse Bener, 2017, JSEP 29(4) | https://uhra.herts.ac.uk/id/eprint/6277/1/Published_Version.pdf | 30-file cap; significant in 161 of 274 modules |
| Hotspot patterns (WICSA 2015) and the TSE extension | Ran Mo, Yuanfang Cai, Rick Kazman, Lu Xiao (and Qiong Feng, TSE) | summary: https://blog.acolyer.org/2016/06/10/hotspot-patterns-the-formal-definition-and-automatic-detection-of-architecture-smells/ ; TSE: https://www.cs.drexel.edu/~yc349/papers/2019/tse2019.pdf | implicit cross-module dependency; unstable interface thresholds 10 and 2; crossing threshold 4; DV8. WICSA definitions UNVERIFIED |
| Detecting software modularity violations (CLIO) | Sunny Wong, Yuanfang Cai, Miryung Kim, Michael Dalton, 2011, ICSE | https://2011.icse-conferences.org/content/detecting-software-modularity-violations.html (abstract); slides https://www.slideshare.net/miryung/icse-2011-research-paper-on-modularity-violations | structural versus history scope; 40 and 66 percent precision on Eclipse JDT and Hadoop |
| When do changes induce fixes? (SZZ) | Jacek Sliwerski, Thomas Zimmermann, Andreas Zeller, 2005, MSR | https://www.st.cs.uni-saarland.de/publications/details/sliwerski-msr-2005 (metadata) | fix-inducing changes; needs issue links |
| The impact of tangled code changes | Kim Herzig, Andreas Zeller, 2013, MSR | https://www.microsoft.com/en-us/research/?p=165196 | up to 15 percent of bug fixes tangled |
| Non-essential changes in version histories | David Kawrykow, Martin P. Robillard, 2011, ICSE | https://2011.icse-conferences.org/content/non-essential-changes-version-histories.html | up to 15.5 percent non-essential method updates |
| The promises and perils of mining git | Christian Bird, Peter C. Rigby, Earl T. Barr, David J. Hamilton, Daniel M. German, Premkumar Devanbu, 2009, MSR | https://www.microsoft.com/en-us/research/?p=160145 | history rewriting; reasons to pin the anchor |
| Don't touch my code! | Christian Bird, Nachiappan Nagappan, Brendan Murphy, Harald Gall, Premkumar Devanbu, 2011, ESEC/FSE | https://www.microsoft.com/en-us/research/?p=161465 ; https://neverworkintheory.org/2011/09/05/dont-touch-my-code.html | ownership and defects on Windows Vista and 7; the 5 percent minor-contributor cut is UNVERIFIED |
| Code ownership and software quality: a replication study | Michaela Greiler, Kim Herzig, Jacek Czerwonka, 2015, MSR | https://www.microsoft.com/en-us/research/publication/code-ownership-and-software-quality-a-replication-study/ | replication; an open-source replication casts doubt |
| A large-scale empirical study of just-in-time quality assurance | Yasutaka Kamei, Emad Shihab, Bram Adams, Ahmed E. Hassan, Audris Mockus, Anand Sinha, Naoyasu Ubayashi, 2013, IEEE TSE 39(6) | PDF returned binary; UNVERIFIED beyond search snippets | NS, ND, NF, entropy as change-level metrics |
| Does bug prediction support human developers? Findings from a Google case study | Chris Lewis, Zhongpeng Lin, Caitlin Sadowski, Xiaoyan Zhu, Rong Ou, E. James Whitehead Jr., 2013, ICSE | https://research.google/pubs/does-bug-prediction-support-human-developers-findings-from-a-google-case-study/ | "no identifiable change in developer behavior" |
| bugspots | Ilya Grigorik, 2011, open source (855 stars when read) | https://github.com/igrigorik/bugspots | git-only fix-hotspot heuristic after Google's bug prediction post |
| Tweaking association rules to optimize software change recommendations | Mairieli Wessel, Maurício Aniche, Gustavo Oliva, Marco Gerosa, Igor Wiese, 2017, SBES | https://repository.tudelft.nl/record/uuid:719a062d-bc04-4c34-8003-69fa4f6cd0fd | thresholds must be tuned per project |
| Conventional Commits 1.0.0 | specification | https://www.conventionalcommits.org/en/v1.0.0/ | `fix` patches a bug |
| git docs: gitmailmap, git-log, git-diff, git-fetch, git-clone | git project | https://git-scm.com/docs/gitmailmap ; https://git-scm.com/docs/git-log ; https://git-scm.com/docs/git-diff ; https://git-scm.com/docs/git-fetch | mailmap; `--follow` is single-file; rename similarity default 50 percent; `--shallow-since`, `--unshallow` |
| actions/checkout | GitHub | https://github.com/actions/checkout | fetch-depth default 1; `fetch-depth: 0` for all history |
| Lehman's laws | M. M. Lehman, 1980, Proc. IEEE 68(9) | https://en.wikipedia.org/wiki/Lehman%27s_laws_of_software_evolution ; https://blog.acolyer.org/2020/02/14/programs-life-cycles-laws/ | law II (increasing complexity); primary text not read |
| Getting empirical about refactoring | Michael Feathers | UNVERIFIED: stickyminds.com refused; cited via https://thoughtbot.com/blog/watch-for-turbulence | churn x complexity scatter |
| Package metrics (I, A, D; ADP, SDP, SAP) | Robert C. Martin, 1994 paper and 2002 book | https://en.wikipedia.org/wiki/Software_package_metrics (secondary); NDepend https://www.ndepend.com/docs/code-metrics ; Sonargraph https://eclipse.hello2morrow.com/doc/standalone/content/core_metrics.html | I = Ce/(Ca+Ce); NDepend's 0.7 on normalized D; the 1994 text is UNVERIFIED |
| A metrics suite for object oriented design | Shyam R. Chidamber, Chris F. Kemerer, 1994, IEEE TSE 20(6) | 1991 working paper: https://archive.org/stream/towardsmetricssu00chid/towardsmetricssu00chid_djvu.txt | CBO, RFC, LCOM definitions; no thresholds |
| A complexity measure | Thomas J. McCabe, 1976, IEEE TSE | not read; the threshold 10 is attributed to NIST SP 500-235 (UNVERIFIED) | |
| Software structure metrics based on information flow | Sallie Henry, Dennis Kafura, 1981, IEEE TSE | via Kearney et al. 1986: https://ocw.mit.edu/courses/16-355j-software-engineering-concepts-fall-2005/7112cecd79cfcd4f052d062f1d0a505e_kearney.pdf | length x (fan-in x fan-out)^2, and its critique |
| Cognitive Complexity | G. Ann Campbell, SonarSource white paper v1.7, 2023 | https://www.sonarsource.com/docs/CognitiveComplexity.pdf ; S3776 and S107 defaults from sonar-java source (CognitiveComplexityMethodCheck, TooManyParametersCheck) | 15 and 7; S134's 3 is UNVERIFIED |
| Object-Oriented Metrics in Practice; Detection strategies | Michele Lanza, Radu Marinescu, 2006, Springer; Radu Marinescu, 2004, ICSM | slides https://homepages.dcc.ufmg.br/~figueiredo/disciplinas/lectures/detection-strategy_v01.pdf ; PMD https://github.com/pmd/pmd/blob/main/pmd-java/src/main/java/net/sourceforge/pmd/lang/java/rule/design/GodClassRule.java | God Class, Feature Envy strategies; WMC 47, FEW 5, TCC 1/3 |
| PMD design rules | PMD | https://pmd.github.io/pmd/pmd_rules_java_design.html | ExcessiveParameterList 10, CyclomaticComplexity 10 and 80, CouplingBetweenObjects 20 |
| Exploring the structure of complex software designs | Alan MacCormack, John Rusnak, Carliss Y. Baldwin, 2006, Management Science 52(7) | https://ideas.repec.org/a/inm/ormnsc/v52y2006i7p1015-1030.html (metadata) | propagation cost (formula UNVERIFIED) |
| Large-Scale C++ Software Design | John Lakos, 1996, Addison-Wesley | https://www.informit.com/store/large-scale-c-plus-plus-software-design-9780201633627 | levelization, CCD; NCCD per Sonargraph |
| Do code clones matter? | Elmar Juergens, Florian Deissenboeck, Benjamin Hummel, Stefan Wagner, 2009, ICSE | https://arxiv.org/pdf/1701.05472 | inconsistent clone changes and faults |
| An empirical study of code clone genealogies | Miryung Kim, Vibha Sazawal, David Notkin, Gail C. Murphy, 2005, ESEC/FSE | https://dada.cs.washington.edu/research/tr/2005/04/UW-CSE-05-04-01.pdf | 27 to 38 percent consistent change; short-lived clones |
| jscpd | Andrey Kucherenko | https://raw.githubusercontent.com/kucherenko/jscpd/master/docs/rust.md | min tokens 50, min lines 5 (Rust engine table) |
| On the criteria to be used in decomposing systems into modules | David L. Parnas, 1972, CACM 15(12) | https://cse.sc.edu/~mgv/csce330f24/ParnasCriteria.pdf | information hiding as the reason co-change across modules is a smell |
| Refactoring (smell catalog) | Martin Fowler (with Kent Beck for the smells chapter), 1999 and 2018, Addison-Wesley | Fowler's site lists refactorings, not smells; names confirmed via https://homepages.dcc.ufmg.br/~figueiredo/disciplinas/lectures/bad-smells_v01.pdf (secondary) | Shotgun Surgery, Divergent Change, Feature Envy, Data Clumps, Primitive Obsession, Long Parameter List |
| Making Software, ch. 8 (Beyond lines of code) | Israel Herraiz, Ahmed E. Hassan, 2010, O'Reilly | UNVERIFIED (403) | complexity metrics track size |
