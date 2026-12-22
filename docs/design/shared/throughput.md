# Development throughput: where the time goes and how to get about 10x

> **Status:** draft | **Owner:** frob | **Decisions:** none | **Audience:** contributor

A dated audit (2026-12-18/19) of the end-to-end loop on the one development host: builder agents,
the coordinator's landing, CI, release. Every number is labelled **[M]** (measured, with its
source) or **[E]** (estimate, with its basis). Nothing here was measured by running cargo, tests or
the self-check: sources are `gh run view` job and step times, git history of `dev-next`, the ledger
(`origin/frob-tickets` events), leftover build logs under `C:/t`, and the host's hardware.
Companion pages: [build-test-ci.md](build-test-ci.md) (CI layout, fast lands, the train, suite time).

## Summary

The machine is not the main bottleneck. The **red line** is: 73% of `experimental` CI runs in the
last two weeks were red, and 25 of the last 29 red runs failed on a static gate (clippy, rustdoc,
fmt, typos, ticket doctor, profile coverage, the self-check) that a local pre-push gate could run in
minutes. Each red costs a 40-60 min CI round trip, and `main` has not moved for 48 h (299 commits
behind `dev-next`). A 10x gain in commit-to-`main` lead time comes from fixing that and from the
ceremony around closing tickets. Build-farm tuning gives about 2x in machine time per ticket on top.

| # | Change | Kind | Expected gain | Effort | Risk |
|---|---|---|---|---|---|
| 1 | Pre-push fast gate on the batch (fmt, typos, clippy and rustdoc on touched crates plus reverse deps, ticket doctor, profile coverage, self-check scoped to the batch), then push | a/b | red rate 73% to under 25% [E]; lead time to `main` from about 2 days to under 4 h | 3 | low |
| 2 | Ticket doctor and other ledger-state ratchets out of the required CI set (scheduled job or pinned ledger oid) | a | removes 7 of 29 reds [M] that no code change caused | 1 | low |
| 3 | Persistent warm builder slots: fixed worktree path plus fixed target dir per slot, reused across tickets, never deleted | a | cold 3.5 min plus disk churn per ticket to about 30-60 s warm [E]; sccache hits up from 43% [E] | 1 | low |
| 4 | One evidence run shared by every ticket at the same head and suite; evidence from `frob test run --base` selection, not `-p crate` | b | 44% of nextest evidence runs are duplicates [M]; selection runs about 5-10x fewer tests [E] | 3 | low |
| 5 | Windows nextest sharded (archive once, 3 partitions) and `rust-lld` on Windows | a/b | CI critical path 42-52 min to about 20-25 min [E] | 3 | medium |
| 6 | Generated aggregates (docs/README.md, rules README, frob.lock, tutorial MANIFEST) regenerated once per batch by the lander, never in builder commits | a/b | removes the top conflict hotspots [M] and one of the two gen runs per slice | 2 | low |
| 7 | Close on land: a landed commit that is an ancestor of the base closes its ticket without a lease and a separate measured run | b | 362 `E-EVIDENCE-MISSING` close failures [M] become zero | 2 | medium |
| 8 | Train: fix the four friction tickets, then make the train the only landing path | b/c | coordinator cherry-pick and clippy work (about 4-8 min per batch) leaves the critical path | 11 | medium |

## 1. Measurements

**Host [M].** i7-10850H, 6 cores / 12 threads, 15.8 GB RAM (8.7 GB free while measuring), one
512 GB NVMe, C: 25 GB free, NTFS, Defender real-time scanning on (exclusions unreadable without
admin). Builders run with `CARGO_BUILD_JOBS=2`, one target dir each (C:/t/b21 alone is 18 GB).
`C:/t` holds 523 entries and `git worktree list` in the landing clone lists 489 worktrees.

**Throughput [M] (git log of `origin/dev-next`).** 373 non-merge commits from 2026-12-15 to
2026-12-18 (about 93 a day), referencing 216 distinct tickets; 170 tickets had one commit, 19 had
three or more. Follow-up commits in that window: 14 "clippy" fixes, 7 fmt/style, 12 regenerations,
20 baseline edits, 22 `ack:` commits: about 20% of commits repair or re-derive something.

**CI outcomes [M] (`gh run list`, `ci.yml`, branch `experimental`, 2026-12-05..19).** 48 success,
129 failure, 23 cancelled: **27% green** of completed runs. Last green: run 49949764707
(2026-12-17 01:20). Since then 25 consecutive reds; `main` last moved 2026-12-16 20:20 local, and
`origin/main..origin/dev-next` is 299 commits.

**Why the last 29 red runs were red [M]** (failing steps per run; a run can have several):

| Failing step | Runs |
|---|---|
| self-check (`frob check`, rules only, `--skip-tools`) | 18 |
| clippy (18 job instances: Linux 7, Windows 11) | 11 |
| ticket doctor ratchet (reads the live ledger ref) | 7 |
| profile (`leaf commands with no scenario`) | 8 |
| rustfmt | 5 |
| typos | 3 |
| rustdoc (`Docs`) | 2 |
| nextest | 4 |
| cargo-shear | 1 |

Only 4 of 29 red runs involved a failing test. 10 failed with neither tests nor the self-check.

**CI job wall [M]** (green run 49949764707; red runs are similar until they fail):

| Job | Wall | Largest steps |
|---|---|---|
| rust (windows-latest) | 42 min (37-52 across runs) | nextest 1799 s, gen 277 s, clippy 213 s, docs 122 s |
| profile | 21 min | profile every command 1178 s |
| frob-self | 17.5 min | self-check 880 s, doctor 65 s |
| rust (ubuntu-latest) | 16 min | nextest 548 s, clippy 73+73 s, docs 67 s |
| fuzz | 7-35 min | off the critical path |
| dev artifacts + publish | 64 min after `ci required` | five targets, macOS x86 serial after arm |

The suite is about 11,000 tests [M, CI logs]; nextest execution (after build) is 320-780 s on Linux
and 1050-1270 s on Windows. Release workflow runs take 1.5-3.3 h [M].

**Evidence [M] (ledger evidence events captured 2026-12-18/19, 100 records).** 72 nextest
records, all whole-package (`-p crate [-p crate...]`, 70 to 2,324 tests each), none from selection.
40 distinct (head, ref) pairs: **32 records (44%) repeat a suite already run at the same head**, 30 of
them for a different ticket (up to 8 tickets each re-ran `-p grimble` at one head, about 19 s apart).
28 further records are `git merge-base --is-ancestor` commands: evidence manufactured to close tickets
that had already landed.

**Closing [M] (ledger comments).** 362 comments read "host-land: landed at ... but not closed:
E-EVIDENCE-MISSING". Next: E-USAGE 11, E-LEASE-HELD 10, E-DONE-CRITERIA-UNBOUND 8. Land events:
278 on 2026-12-17 (a backfill), 26 on 12-18, 63 on 12-19.

**Hot files [M]** (touches in 373 commits): docs/README.md 47, grimble-model check.rs 34,
grimble-bind caps.rs 32, docs/reference/rules/README.md 29, Cargo.lock 25, frob.lock 22,
docs/tutorial/MANIFEST.toml 20. Four of the top seven are generated or lock files.

**Local builds [M] (369 `Finished` lines in C:/t/*.log).** Median 29 s, p90 179 s, max 1594 s.
`time` lines: median 185 s, p90 230 s. One builder's gen loop (b207): attempt 1 failed (an
`include_str!` of a generated page that did not exist yet), 2 took 3 m 50 s, 3 took 1 m 06 s, 4 took
4.5 s: four gen runs for one change.

## 2. Where wall-clock time goes: top 10 sinks

Ranked by wall time lost per landed batch of about 5 tickets. The red-line items dominate because
they serialize everything behind them.

| # | Sink | Cost | Basis |
|---|---|---|---|
| 1 | Red CI round trips on `experimental`: push, wait, read, fix, push | 40-60 min per red, about 2.7 reds per green; main frozen 48 h now | [M] run list, job walls |
| 2 | Windows `rust` job as the CI critical path | 37-52 min per run, nextest 30 min of it | [M] |
| 3 | Closing ceremony: lease, measured evidence, retry after host-land | 362 failed closes; each fix-up is minutes of agent and coordinator time | [M] count, [E] minutes |
| 4 | Whole-package evidence runs, repeated per ticket | 5-6 min each per crate; 44% duplicates | [M] dupes, [E] times from brief |
| 5 | Cold builds per builder (fresh target dir per ticket, deleted after) | about 3.5 min each, plus 4-20 GB disk churn | [M] logs p90 179 s, b21 18 GB |
| 6 | Coordinator serial landing: cherry-pick, workspace clippy, fmt, push | about 4-8 min per batch, one at a time | [E] from brief |
| 7 | The self-check, locally and in CI | 880 s in CI; locally RAM-bound to one at a time | [M] CI, [E] local |
| 8 | Generated-file regeneration and conflicts | two to four gen runs per slice, 12 regen commits in 4 days | [M] |
| 9 | Profile job (21 min) that only guards command budgets | not on `ci required`'s path but failed 8 of 29 reds on a coverage check a 1 s test also has | [M] |
| 10 | Train enqueue and drain | 3-9 min per enqueue, drains of 5-7 tickets much longer, lease and SCOPE001 friction | [E] from brief, tickets below |

## 3. Is one builder at a time best? The binding constraint

**What binds [E, from the host numbers].** For compile throughput the order is RAM, then disk, then
CPU. RAM: the guard keeps 8 GB free, so about 7 GB is shared by all builders; one rustc on a large
crate (gob-symbols is 57k lines, grimble-bind 34k) plus an MSVC link of a test binary takes 1.5-3 GB,
so two or three heavy compiles fit. Disk: 25 GB free against 4-20 GB per target dir allows two or
three warm dirs. CPU: 3 builders x 2 jobs uses 6 of 12 threads. The cargo build lock only binds if
builders share a target dir.

**But compiling is not what limits lead time.** A builder spends most of its wall in the agent
(reading, editing, reasoning), not in cargo [E: no session timings are recorded; the log median
build is 29 s]. Three builders at two jobs already produced about 54 tickets a day. More builders
raise throughput only while CI is green and landing keeps up; today neither is true, so the
coordinator and the red line are the bottleneck, and a fourth builder would mostly add rebase work.

Options compared [E unless noted]:

| Option | Gain | Cost / risk | Verdict |
|---|---|---|---|
| Persistent slots (fixed worktree path and target dir per slot, `git switch` per ticket) | warm builds (30-60 s instead of 3.5 min); sccache keys stable, since rustc args carry absolute paths | needs slot discipline in the builder brief | **do first** |
| Shared target dir across worktrees | dependencies built once (about half the disk) | cargo's build-dir lock serializes all builders; workspace crates still rebuild per path | no, unless slots share one path |
| Per-agent target dir on a RAM disk | faster I/O | RAM is the scarcest resource | no |
| Dev Drive (ReFS, Defender performance mode) for C:/t, or Defender exclusions | Microsoft cites up to about 25-30% on builds; unverified here | needs admin and about 40 GB of the 25 GB free | measure after disk cleanup |
| `rust-lld` as the MSVC linker | link of test binaries often 2-4x faster | rare incompatibilities; easy revert | **do, measure** |
| Debug info | already `debug = 0` and `strip` in dev/test | none left | done |
| Feature unification (cargo-hakari workspace-hack, or cargo's `resolver.feature-unification` if the pinned cargo has it) | `-p a -p b` combinations stop rebuilding deps with other features; evidence uses dozens of combinations [M] | hakari adds a crate to maintain | **do after slots** |
| Split the heavy crates (gob-symbols, grimble-bind, frob) | more parallel codegen, smaller rebuild cones | weeks of refactor; COH rules already push this way | later |
| `CARGO_BUILD_JOBS` 2 to 3-4 with 2 builders | each build about 1.5x faster | RAM peaks | try with 2 slots |

Recommendation: **two or three persistent slots, warm**, not more builders. Re-measure after
items 1-3 of the plan; if CI is green at least 80% of the time and the lander keeps up, add a slot.

## 4. Savings we miss

- **Affected-only testing exists and is unused for evidence.** `frob test run --base <ref>`
  (crates/frob-tests: `touched_set`, `select_tests` over the symbol graph, widening to the crate on
  an unresolved edge) selects tests reaching the changed symbols. Every recent evidence record is a
  whole `-p crate` run instead. Use selection for evidence and the dev loop; keep whole crates for
  the batch gate and full CI.
- **Duplicate evidence.** Key evidence by (tree digest of the run's cone, ref, toolchain) and let
  every ticket at that head bind the same record. Measured: 44% of recent runs were duplicates.
- **b2 as built (decided).** `ticket evidence add` (and the milestone variant) keeps passing test-runner
  runs (nextest, pytest, vitest, jest, dotnet, unity) in `<common git dir>/frob-evidence-runs/<key>.json`, shared by every
  worktree. The key is blake3 of (`HEAD^{tree}`, provider, ref, toolchain); the toolchain is `cargo -vV` for nextest and
  the provider name otherwise. A later add with the same key appends the stored record to its own ticket with its own
  `--accepts` and the current head, runs no tests, and warns that it reused a run; `--fresh` forces a measurement. Only a
  clean tracked tree is keyed, only a passing measured run with an intact blob is reused, and `command`, `file`,
  `attestation` and `--coverage` runs never are. The cone is the whole tree for now, which is always sound; a narrower
  cone (the crates a run depends on, from the symbol graph) is the deferred refinement and only changes the digest.
  Deferred: sharing across clones (the cache is per repository), expiry of old run files, and a ledger-side index
  that lists which tickets bound a run.
- **Docs-only and generated-only changes.** CI already routes docs-only diffs to a cheap job
  (`crates/gob-dev/changes.toml`). Locally, a diff touching only `docs/design/`, `changelog.d/` or
  ledger files needs no nextest evidence; a criterion bound to "docs build" should take the gen or
  link check as its evidence.
- **Gen twice (or four times) per slice.** Builders should run `cargo dev gen` once at the end,
  and not commit aggregate pages; the lander regenerates once per batch. The b207 failure (an
  `include_str!` of a page gen writes) is a bootstrap cycle worth its own fix: a missing embedded
  page should build as a placeholder that `gen --check` reports.
- **Self-check result cache by content digest.** The cone-keyed tool memo (~FGKJCXP) exists for
  cargo stages. Extend the same key to rule results per file digest, so a repeated check on an
  unchanged tree is a lookup; that is what makes running it in the pre-push gate affordable.
- **Clippy per touched crate in the dev loop, workspace once per batch.** Today the coordinator
  runs workspace clippy per land and still misses Windows-target and `--all-features` findings
  (clippy failed on Windows CI in 11 job instances). Use the exact `cargo dev ci --step clippy` argv
  scoped to `-p` touched plus reverse deps.
- **Rustdoc is not run locally at all** (frob.toml: the workspace `cargo doc` OOM-killed the box).
  `cargo doc --no-deps -p <touched>` with `-D warnings` is cheap; 2 reds were rustdoc (both OSes).
- **typos is optional locally** (`optional = true` in frob.toml) and failed CI 3 times. It is a
  prebuilt binary that runs in about a second; make it a prerequisite of the pre-push gate.
- **The profile coverage test** (`crates/frob-docgen/tests/it/profile_coverage.rs`) catches the
  "leaf command with no scenario" failure in seconds, but only when frob-docgen's tests run; it is
  a reverse dependency of every CLI crate, which touched-crate testing misses. The gate must include
  reverse dependencies.
- **CI on dev branches.** `changes` already diffs against the newest green run. Keep the full run
  on `experimental` and `main`; for pushes to `dev-next` (if CI is ever added there) run the
  affected jobs only.

## 5. Ceremony versus safety

| Activity | Safety it buys | Verdict |
|---|---|---|
| Full CI on `experimental`/`main`, `ci required` before `main` | the red/green net | keep, make faster |
| Pre-merge fast gate on the batch | keeps the net green | **add** (missing today) |
| Per-slice whole-crate suites by every builder | little beyond selection plus the batch gate | replace by selection; whole crates once per batch |
| Evidence per ticket, re-run per ticket | provenance | keep the record, share the run |
| Measured evidence to close an already-landed ticket | none: the land is the evidence | drop (close on land) |
| Double gen per slice, generated aggregates in builder commits | none; creates conflicts | move to the lander |
| Changelog fragment per ticket | release notes | keep; one file per ticket never conflicts |
| Ticket doctor ratchet as a required CI step | ledger hygiene | move to a scheduled job or advisory; it reds code CI on ledger state |
| Separate reviewer for `accept`/grants | independent approval (owner policy) | keep; batch reviews per landed batch |
| `ack:` commits for drift (22 in 4 days) | doc/code binding | keep; fold into the ticket's own commit where possible |

**Best practice and fit.** Trunk-based development with a merge queue: test the change (affected
set) before merge, test everything after merge, stop the line on red and bisect (Google TAP, Uber
SubmitQueue; already the stated policy in build-test-ci.md "Fast lands"). What this repo lacks is
the cheap pre-merge half: it pushes untested static gates to post-merge CI, which then spends most
of its time red. A merge queue only helps if what it checks matches what CI fails on. Flake
quarantine: nextest `retries = 0` in the `ci` profile; set `retries = 1` with flaky tests reported
(nextest marks them FLAKY) and a reviewed quarantine list, so a flake neither reds the line nor
hides. Test impact analysis: built (frob-tests); use it.

## 6. Plan

Effort in points (1 about half a day of a builder). Gains are [E]. "New ticket" means none exists;
the title given is the proposed one.

### (a) Config and workflow, no code

| # | Change | Gain | Pts | Risk | Ticket |
|---|---|---|---|---|---|
| a1 | Coordinator pre-push gate, as a script over existing commands: `cargo fmt --all --check`; `typos`; `cargo clippy -p <touched+rdeps> --all-targets --all-features -- -D warnings`; `cargo doc --no-deps -p <touched>` with `RUSTDOCFLAGS=-D warnings`; `cargo nextest run -p frob-docgen -p gob-dev` (parity and coverage tests); ticket doctor; one self-check per batch (not per ticket) when RAM allows. Push to `experimental` once per green batch, not per land | reds from 73% to under 25%; each avoided red saves 40-60 min | 2 | low | new: "pre-push batch gate for the lander" |
| a2 | Ticket doctor: remove from `ci required` (keep the step, `continue-on-error`, or move to a scheduled workflow) | -7 of 29 reds | 1 | low: hygiene still reported | new |
| a3 | Builder brief: persistent slots `C:/t/slotN` (worktree) plus `C:/t/slotN-target`, reused across tickets; `git switch -c` per ticket; delete only on disk pressure | 2-3 min per ticket; disk churn gone | 1 | low | brief change, no ticket |
| a4 | Builder brief: evidence from `frob test run --base origin/dev-next`; whole crates only when selection reports unresolved edges | 5-6 min per slice to about 1 min | 1 | low: batch gate and CI still run all | brief change |
| a5 | `.cargo/config.toml`: `[target.x86_64-pc-windows-msvc] linker = "rust-lld"` (measure a cold `cargo nextest run --no-run -p frob-cli` before and after) | links 2-4x faster, Windows CI and local | 1 | low, revertable | new |
| a6 | nextest `ci` profile: `retries = 1`, flaky list surfaced in the junit report and the CI summary | flake reds become reports | 1 | low | new |
| a7 | Builders stop committing generated aggregates (docs/README.md, rules README, tutorial MANIFEST, frob.lock where generated); lander runs `cargo dev gen` once per batch | conflicts on the 4 hottest files gone; one gen per slice | 1 | low | brief change plus lander step |
| a8 | Disk: prune the 489 worktrees and stale `C:/t` scratch (keep b21, running agents' dirs), then try Dev Drive or Defender exclusions for C:/t | headroom for 3 warm slots; maybe 20-30% builds | 1 | low | none |

### (b) Small code changes

| # | Change | Gain | Pts | Risk | Ticket |
|---|---|---|---|---|---|
| b1 | `cargo dev ci --fast --since <ref>`: a1 as one gob-dev command, steps from `ci.rs`, packages from `cargo dev changes` plus reverse deps; parity test keeps it equal to CI's steps | a1 for every agent, not only the coordinator | 3 | low | new |
| b2 | Evidence reuse: a run keyed by (cone tree digest, ref, toolchain, provider) binds to every leased ticket at that head that asks for it | -44% evidence runs | 3 | low | new |
| b3 | Close on land: `host-land` and cherry-picked lands close a ticket whose commit is an ancestor of the base, recording a `land` evidence kind; criteria bound to tests still need test evidence, taken from the batch gate's run | 362 failed closes to 0; no `merge-base` evidence | 2 | medium: weakens per-ticket proof for unbound criteria; keep bound ones | new |
| b4 | Windows nextest sharding: `cargo nextest archive` once, 3 `--partition count:i/3` jobs; insta `--unreferenced reject` stays on the Linux job; update `ci_parity` | Windows leg 42 to about 20 min | 3 | medium: archive transfer on Windows | follow-up named in build-test-ci.md |
| b5 | Gen bootstrap: an embedded page missing at build time builds as a placeholder that `gen --check` reports | removes the failing first gen run | 1 | low | new |
| b6 | Profile job: run only the coverage check on every push, the 20-min budget profile hourly with the dev gate | 21 min of runner time per push | 1 | low | new |
| b7 | Train friction: 01MA65AZBDDTMCXQ5V2QZK7WFD (queued lease blocks follow-ups), 01MA65B0EX90C8JEPC31BNWGR6 (SCOPE001 ignores queued base), 01MA65B15DSD3CJVKNWBGVDVTD (several tickets per `--train`), 01MA65B1ZX00JW9X1Q1891NPH1 (land noise) | train usable without the coordinator | 11 | medium | those four |

### (c) Bigger projects

| # | Change | Gain | Pts | Risk |
|---|---|---|---|---|
| c1 | Self-check incremental by content digest: per-file rule results cached; the check on a batch re-evaluates only the diff's cone (the cone already exists for `--ticket`); full run on CI | local self-check from minutes to seconds on a warm cache; affordable pre-push | 8 | medium: cache invalidation for cross-file rules |
| c2 | Workspace-hack (cargo-hakari) or cargo's feature unification setting | fewer dep rebuilds across `-p` combinations | 3 | low |
| c3 | Split gob-symbols, grimble-bind and frob along their COH seams | smaller rebuild cones, more parallel compile | 13+ | medium |
| c4 | Train as the only landing path, with the batch gate (b1) as its union check and pipelined CI (below) | coordinator off the critical path | 8 | medium |

### Order

1. a2, a1, a6 (stop the bleeding: green `experimental`, release again). 2. a3, a4, a7, a5, a8
(builder loop). 3. b1, b2, b3 (make the gate and evidence cheap for everyone). 4. b7 then c4
(train). 5. b4, b6 (CI wall). 6. c1, c2, c3.

## 7. The train

Today a train check is one sequential union run over the candidate with base findings cached by oid,
and bisection only on red (build-test-ci.md "Fast lands (land train)"). With a measured red rate
near 1% at design time this is near optimal for one host: speculative parallel checks of stacked
candidates (Uber-style) need a second target dir and twice the RAM, which this host does not have.
Recommendations:

- **Fix first**: the four friction tickets in b7. The lease one matters most: while queued tickets
  hold leases, builders serialize on files, which is exactly the parallelism the train should
  free. Stacked enqueue (SCOPE001 counting queued tickets as base) lets a builder queue HB3 on HB2.
- **What the union check runs**: b1's gate over the union diff (fmt, typos, clippy and rustdoc on
  touched crates plus reverse deps, selected tests, scoped self-check). That aligns the train with
  what CI actually fails on; today 25 of 29 reds would have been caught by it.
- **Batching**: keep `train_max = 8` and grow-on-green; drain on a timer or when the queue holds 4+,
  not per enqueue, so the expensive union check amortizes (the 3-9 min per-enqueue cost is mostly
  the cheap rules and the check, paid per ticket today).
- **Speculation that fits one host**: pipeline across CI, not across local checks. Land batch k to
  `dev-next` on a green local union check and push `experimental`; build batch k+1 on top
  immediately without waiting for CI (post-merge CI, the owner's 2026-12-19 rule that red base CI
  blocks only the default branch allows this). On a red CI result, bisect batches since the last
  green by lands (each batch is one commit range) and requeue the culprit's members.
- **Evidence in the train**: one run per candidate binds to every member (b2), instead of one run
  per member at the same head.

## 8. Not measured, and how to measure it

- Builder agent wall per ticket and its split (thinking versus cargo): not recorded anywhere I could
  read. Add start/end stamps to the builder report or the lease.
- Local self-check wall and peak RAM, local per-crate nextest wall: no logs found; the brief's 5-6
  min per crate is taken as given. `cargo dev ci` prints suite wall from junit; keep those logs.
- sccache hit rate per builder and why (path-sensitive keys are the suspicion, not verified):
  `sccache --show-stats` at the end of each builder.
- Effect of rust-lld, Dev Drive and Defender exclusions: unmeasured; each is a before/after of one
  cold build.
- Train enqueue/drain timings: taken from the brief; the train state does not keep durations. Add
  phase timestamps to `state.json` results.
- How often builder work was redone after a conflict: only proxies (19 tickets with 3+ commits,
  20% follow-up commits); cherry-pick conflicts are resolved in the landing clone and leave no trace.
- CI cache effectiveness (sccache GHA hit rate on runners): not in the step summaries read here.
