# Performance audit, 2026-12

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** maintainer

This audit measured where `frob check` and `grimble check` spend their time on this repository, using
`frob check --timing` output, the per-run `.frob/telemetry.jsonl` and `.grimble/telemetry.jsonl` stage
lists (median over the last 40 runs of a development checkout), and two instrumented dev-profile runs of
`frob check --skip-tools` from a cold worktree, one before and one after the fixes. Other builds were
running on the same machine, so absolute numbers carry noise of tens of percent.

## Where the time goes

`frob check` stages, median over 40 runs, in seconds:

| Stage | Median | Max | Note |
| --- | --- | --- | --- |
| repo:pm037 / pm038 | 120 | 122 | exactly the hard-coded graph timeout, every run |
| repo:cov001 | 106 | 307 | call adjacency built twice, file text cloned per symbol |
| error-flow | 34 | | not profiled |
| repo:ledger | 31 | 189 | reindex replay re-reads every blob per commit |
| repo:test001 | 17 | | |
| file-rules | 14 | 463 | not profiled |
| graph | 11 | | |
| sibling:grimble | 700 to 750 | | a cold grimble check, see below |

`grimble check` stages on a cold cache, median: binding 425 s (1 s when the bind cache hits), log 86 s,
architecture 83 s. A CI checkout is always cold, so CI always pays the cold cost.

## Fixed in this change

1. COV001 built its call adjacency twice (once for the must set, once for the maybe set), each pass
   re-scanning every callable body for called names, and copied each file's whole text once per symbol
   record just to ask `is_test_fn`. The adjacency is now built once and the maybe graph extends a clone
   of it, and the text is passed by reference. Findings are unchanged (the frob-obligations suite passes).
   Ticket 01M9KP6M6PW2B5X42ZED2KJ8PR. Measured `repo:cov001`: 109.5 s before, 61.8 s after.
2. The design graph behind PM037 and PM038 ran `grimble graph --json`, a full cold grimble check, under a
   hard-coded 120 s limit. On a cold tree it was killed at 120 s every run (the TimedOut warning seen in
   CI), the work was discarded, both rules were skipped, and the grimble sibling stage then repeated the
   cold bind. The limit now follows `[check] sibling_timeout_secs`, which is already the bound for the same
   tool. Ticket 01M9KP6T7ME629263NJ1B0SRBJ. Measured: `repo:pm037` was 120.5 s and skipped before; after, it
   completed in 383 s and PM037 and PM038 actually ran (`repo:pm038` 0.6 s). The sibling stage went from 700 s
   to 515 s, since the graph run warmed the grimble caches. Net cold wall time for the two is about the same
   (820 s before, 899 s after); the gain is that two rules that were silently skipped now run. Removing the
   duplicated cold work is ticket 01M9KQVAN8KH3Q02789ZWFB24B below.

## Ticketed, not fixed

| Ticket | Scope | Finding |
| --- | --- | --- |
| 01M9KQV9EH55GQXF5WZ422RHNT | crates/grimble-check | Cold grimble spends 425 s in binding, 86 s in log and 83 s in architecture. Largest single cost; needs a per-stage profile of a cold run. |
| 01M9KQVAN8KH3Q02789ZWFB24B | crates/frob-check | The PM037 graph run and the grimble sibling stage each run a cold grimble check and share no bind cache; run them once or share the result. |
| 01M9KQV7PYTMTJ2Q6YQHEGDE7A | crates/frob-ledger | `reindex_replay_findings` replays up to 20 reindex commits, re-reading every blob per commit with no blob-oid cache (30 to 68 s). |
| 01M9KQVBGA0WV995C535WMESKQ | crates/frob-tests | `is_test_fn` hashes the whole file text per symbol record, O(records times file size). |
| 01M9KQVCM535Y0QRTT6V5FX4B3 | crates/frob-check | `error-flow` (34 s) and `file-rules` (14 s median, 463 s max) are unprofiled. |

Also noted: the grimble per-file parse timeout is 2 s of wall clock (`gob-languages` `ParseLimits`), so under
CI load a slow runner can turn a parse into a timeout and change results. It was not measured here.

## Verification

Verified: `cargo fmt --check`, `cargo clippy -D warnings` on frob-obligations, frob-ledger and frob-check,
the frob-ledger tests (including the new `graph_spec` test), and the frob-obligations integration suite.
Not verified: three tests fail in this worktree in code this change does not touch
(`coverage::tests::a_tested_language_without_a_report_is_a_finding`,
`coverage::tests::the_missing_report_remedy_is_a_complete_command`, and in frob-check
`typefacts::tests::tsc_strict_stage_marks_unreported_typescript_clean` plus
`check::a_failing_tool_stage_yields_tool001_outside_the_budget`); they were not compared against a clean
base. Timings are from a dev-profile build on a loaded machine and are indicative, not benchmarks.
