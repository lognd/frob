# Tickets

> **Status:** draft | **Owner:** frob | **Decisions:** none | **Audience:** contributor

15 new tickets (47 points), 19 to change, 7 to close, 18 that are built and still open. [tickets.json](tickets.json) has the same content for a script; its fields are those of the language review.
Compared with the ledger on 24 December 2026. Where the ledger or the code has moved on, they are right: adapt the ticket.

**Sections 1 to 3 are in the ledger since 24 December 2026, FN14 since the day after. Do not enter them a second time.** Left: section 4, the 18 tickets that are built and still open, and the text of section 5. The owner agreed to that text, but the two procedures are not changed yet.

| Step | New tickets | Existing ones that belong to it |
|---|---|---|
| 0. First: one line again | FN02 (3) | - |
| 1. Settings and text | FN01 (1), FN03 (2), FN14 (3) | 0P0JKSZ |
| 2. Quick checks on GitHub | FN04 (5), FN05 (3), FN06 (3) | 8E4NFRH |
| 3. The full test run | FN07 (5), FN08 (3), FN09 (1) | 47XN44N |
| 4. Tickets close by themselves | FN10 (3), FN11 (2), FN16 (3) | A9JS95F, JD9KGJA, 4GN181M |
| 5. Limit and search | FN12 (5), FN13 (5) | TTT7E5Z, V2F3AGK |

## 1. Create

### Step 0. First: one line again

**FN02 - Bring `dev-next` and `experimental` together again, and read the ledger against `dev-next`** `01MANH32P6G0R2B7233HK93WQN`<br>
3 points - chore - [FL5](01-design.md#fl5) - parent `01MAGAR54YDQTVZHSXT30KA66Z`

The branches split at `ca3e2f1d788` on 23 December. `dev-next` lacks 37 commits: release 0.533.12, the workflow for macOS, the Windows tests in three parts, sccache for the binaries. `experimental` lacks 116 commits, and no CI run has ever seen them. Merge `experimental` into `dev-next` once, with a merge commit. At least ten files conflict, among them ci.yml, release.yml, design/model.grmb, docs/contributing/release.md and two tests of the release workflows.

- [ ] The merge commit is pushed to `dev-next` and to `experimental`, and `git log origin/dev-next..origin/experimental` prints nothing
- [ ] In ci.yml and release.yml the newer side wins: macOS in its own workflow, the Windows tests in three parts, sccache for the binaries
- [ ] The CI of today has run on the merged commit (it starts with the push to `experimental`), and every red check has a repair ticket
- [ ] frob.toml says `[tickets] ref = "refs/heads/dev-next"`, and a ticket that landed only there counts as landed

Scope: `.github/workflows/**`, `frob.toml`, `design/model.grmb`

### Step 1. Settings and text

**FN01 - Put the landing plan of December 2026 into the repository** `01MANH31YZHTRYBF47YNN879KK`<br>
1 point - docs - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

**Ready to land:** the branch `design/grimble-review` holds the plan as docs/design/shared/throughput-2026-12/, one line in docs/design/README.md and its entries in docs/design/pages.toml. It is a proposal and says so. It is meant to disappear: 02-tickets.md and tickets.json as soon as the tickets are in the ledger, the rest when the last ticket of this list is closed. By then its decisions stand in build-test-ci.md and evidence-classes.md.

- [ ] docs/design/shared/throughput-2026-12/ holds the pages 00 to 03 and tickets.json
- [ ] docs/design/README.md links to it in one line that calls it a proposal, and docs/design/pages.toml lists its pages

Scope: `docs/design/shared/throughput-2026-12/**`, `docs/design/README.md`, `docs/design/pages.toml`

**FN03 - Settings and contributor pages for the new way to land** `01MANH34XFAX6KYPRDC4KRT5SF`<br>
2 points - task - [FL2](01-design.md#fl2), [FL5](01-design.md#fl5), [FL11](01-design.md#fl11) - needs FN01, FN02 - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

No new code. Switches on what is built, stops the runs from hiding results, and says on the contributor pages who runs what. The two procedures outside the repository get the text of section 5 when the owner agrees.

- [ ] frob.toml sets `[worktree] target_slots = 3`, and the second build of a builder on the same slot starts warm
- [ ] ci.yml: one group per branch, `cancel-in-progress: false`, `if: ${{ !cancelled() }}` on every check and test step, the test results are uploaded always
- [ ] docs/contributing/agents.md and dev-loop.md say what a builder runs on the PC and what never (FL2), and that generated files stay out of a ticket (FL11)
- [ ] build-test-ci.md and evidence-classes.md carry the changed decisions from the table at the end of 01-design.md, and no page says that landing or `frob check` runs tests

Scope: `frob.toml`, `.github/workflows/ci.yml`, `docs/contributing/**`, `docs/design/shared/build-test-ci.md`, `docs/design/frob/evidence-classes.md`

**FN14 - COH001 does not judge test functions** `01MANVH2N5M7BRKCJKT6KZVN3F`<br>
3 points - task - [FL12](01-design.md#fl12) - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

The owner agreed on 25 December 2026 (question 2 on the first page). 240 tests were cut into 628 pieces to satisfy the rule, and 43 `frob:tests` lines now stand at the wrong piece. COH002, COH003 and COH004 already skip test files, COH002 and COH004 also test functions (`is_test_path` and `is_test_unit` in crates/grimble-check/src/coh_pass.rs). COH001 is the only one of the four that skips neither.

- [ ] COH001 reports nothing for a function marked as a test and nothing under tests/, in every language that has the rule. Product code is judged as before
- [ ] Its baseline rows and accepts for tests are gone
- [ ] The 43 `frob:tests` lines that name a function only a sibling calls are removed
- [ ] The contributor page about tests says: one test, one behaviour, and a name that says which

Scope: `crates/grimble-check/**`, `crates/*/tests/**`, `docs/contributing/**`

### Step 2. Quick checks on GitHub

**FN04 - Quick checks for one ticket or one batch on GitHub: quick.yml** `01MANH35Q8T3JRXR62RM3C4TJB`<br>
5 points - task - [FL1](01-design.md#fl1), [FL2](01-design.md#fl2), [FL3](01-design.md#fl3), [FL8](01-design.md#fl8) - needs FN02, FN05, FN06, 8E4NFRH - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

One workflow for `try/<HANDLE>` and `batch/<name>`, with the jobs generate, text, lint, structure and verdict. Reuse `cargo dev ci --fast --since` (rustfmt, clippy, rustdoc on the touched crates) and `new_findings()` from .github/scripts/cone-compare.py. The four outside tools (zizmor, actionlint, cargo-deny, cargo-shear) belong to the job lint. GitHub starts a workflow by hand only when the file is on `main` too: it gets there with the next release, or as a commit of its own.

- [ ] Given a branch try/<HANDLE>, when quick.yml runs with `--ref dev-next`, then the commit it pushed (the ticket plus the generated files) carries the mark "quick checks"
- [ ] Given somebody pushes to the branch while it runs, when it ends, then every job has looked at the same commit and the mark stands on that one
- [ ] `quick.yml` on `dev-next` itself is green before the first ticket has to pass it
- [ ] Given `-f tests=frob-lease::it`, when it runs, then these tests run too
- [ ] Given a ticket that edits quick.yml or one of its scripts, when its quick checks run, then the version of `dev-next` is used
- [ ] Given a tree with seven old errors and one new one, when it runs, then it is red and prints exactly the new one, with file and line
- [ ] Given a second push of the same ticket, when its run starts, then the older run of that ticket is cancelled and no other
- [ ] No job that runs code of the ticket has a token that can write
- [ ] The first 20 runs are measured in a comment: median and worst tenth from start to verdict, and how long they waited for a machine

Scope: `.github/workflows/quick.yml`, `.github/scripts/**`, `crates/gob-dev/**`

**FN05 - Pinned checker: a green full run saves the self-check program and its cache** `01MANH33E5DDQ4264A0PW11PWV`<br>
3 points - task - [FL3](01-design.md#fl3) - needs FN02 - parent `01MAGAR54YDQTVZHSXT30KA66Z`

Optimised frob, grimble and crunk, the analysis cache they filled and the key that signed it, saved as one artifact `pinned` (a tar, because an artifact loses file rights and the key must be readable by its owner only). Whoever needs it takes it from the last green full run on `dev-next` (`--event push`). No secret. The first one comes from a run started by hand, because no green run exists yet. Solves Y2BMZGN and BGJZZQT.

- [ ] A green full run on `dev-next` saves it; a red one and a run on another branch do not
- [ ] Given the artifact on another machine, when the self-check runs with it, then it reports hits; with another key it reports none
- [ ] The self-check of an unchanged tree takes under 60 seconds in the job `text`
- [ ] The job that builds it does not use the shared build cache; a test reads the workflow file for that
- [ ] security.md 2.2 names this way beside the one with a secret
- [ ] No artifact found: the job builds one and says so

Scope: `.github/workflows/**`, `crates/gob-dev/**`, `docs/design/shared/security.md`

**FN06 - Structural tests run as a group of their own** `01MANH3479YJ7RCJ620N4YHAN3`<br>
3 points - task - [FL1](01-design.md#fl1) - parent `01MAGAR54YDQTVZHSXT30KA66Z`

27 tests in ten crates read this repository and compare it with a list; 03-evidence.md names them. They need a nextest profile and a list of the ten crates (`-p`, because a profile does not limit what is compiled), so that the quick checks can run them without the other 12,600 tests. New ones go into a module called `structure`, so the filter needs no list.

- [ ] `cargo nextest run --profile structure` runs those 27 tests and no other, and builds only their ten crates
- [ ] Its time on a GitHub machine is in the ticket, split into compiling and running. Over 4 minutes: propose what to move
- [ ] A structural test outside the group that turns a full run red is moved into the group by the repair; the contributor page says so

Scope: `.config/nextest.toml`, `crates/*/tests/**`

### Step 3. The full test run

**FN07 - Full test run after every landing, and a mark on the commit that passed** `01MANH36FEW42SNTQT7R82EFWD`<br>
5 points - task - [FL5](01-design.md#fl5), [FL9](01-design.md#fl9) - needs FN03, FN05 - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

ci.yml runs on `dev-next` instead of `experimental`, and by hand for FL9: all tests on Linux and on Windows in three parts, plus what only the current source can tell. On green, a job writes the mark "all tests" on the commit. The landing procedure moves `experimental` to the newest marked commit, because GitHub refuses a run any push that carries a changed workflow file (ci.yml says so where it moves the tag `dev`). What reads runs of `experimental` today (dev channel, profile comparison, macOS workflow, the script that reads CI errors) reads `dev-next` or the slow lane.

- [ ] Given three landings during a run, when it ends, then exactly one run starts, on the newest commit
- [ ] Given a red step, when the job goes on, then the later steps still run and the test results of both systems are uploaded
- [ ] Given all tests green on both systems, when the run ends, then the commit has the mark. Given one red test, it has not
- [ ] Given a tested commit on `main`, when it is pushed, then the tests do not run again
- [ ] A landing that changes only documentation starts no full run
- [ ] A ticket that touches a path of FL9 lands only after a green full run on its own branch

Scope: `.github/workflows/**`, `crates/gob-dev/**`

**FN08 - Slow lane: command timing, fuzz, cone comparison, binaries, macOS** `01MANH3734EKTG5NWKWG6771V5`<br>
3 points - task - [FL13](01-design.md#fl13) - needs FN07 - parent `01MAGAR54YDQTVZHSXT30KA66Z`

A workflow of its own, every 3 hours on the newest tested commit, and by hand before a release. Takes over 8H64S4D. The check that every command has a timing scenario stays before landing: it is one of the structural tests.

- [ ] No new tested commit: nothing runs
- [ ] At most 6 jobs at the same time
- [ ] Red opens one ticket with an owner and a due date 72 hours later. The same check red again adds a comment, not a second ticket
- [ ] A release is refused while such a ticket is open, and the message names it
- [ ] No machine from GitHub for macOS is reported and is never red

Scope: `.github/workflows/**`, `crates/frob-release/**`

**FN09 - One writer for the build cache** `01MANH37QJE816Z8E2TZDY0WXJ`<br>
1 point - chore - [FL11](01-design.md#fl11) - needs FN07 - parent `01MAGAR54YDQTVZHSXT30KA66Z`

The store is over its 10 GB, and entries that were not used for about 1.5 hours are thrown out. Quick checks and slow lane only read it. Fuzz, command timing and cone comparison no longer save their folders (2.2 GB).

- [ ] Only the full run on `dev-next` writes
- [ ] After one week a comment says how full the store is and how many of the quick checks' requests hit (aim: 80%)

Scope: `.github/workflows/**`

### Step 4. Tickets close by themselves

**FN10 - Proof for bug tickets once per batch, in a side job of the full run** `01MANH38DEHX9CY3VPRYM52KS9`<br>
3 points - task - [FL10](01-design.md#fl10) - needs A9JS95F, TCQMY59 - parent `01MAMTB76B4XGMP317ZCTG18WY`

One build without the changes of all bug tickets that have no proof yet; only their regression tests run. Uses the step of EC12 that takes a ticket's non-test changes out.

- [ ] Given three bug tickets in one run, when the job runs, then it builds once and runs three tests
- [ ] Given a test that passes without the fix, when the job ends, then its ticket stays open and says so
- [ ] Given a tree that does not build, or two tickets on the same lines, then those tickets fall back to the tier `added`
- [ ] The job cannot turn the full run red

Scope: `.github/workflows/ci.yml`, `crates/frob-evidence/**`

**FN11 - A test that vanished needs a line in its ticket** `01MANH393RN6K5QD4X853BEMST`<br>
2 points - task - [FL9](01-design.md#fl9) - needs A9JS95F - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

The list of results of a run is compared with the list of the last tested commit.

- [ ] Given a batch that removes or renames a test, when the full run ends, then the missing names are listed with the ticket that changed their file
- [ ] Given no line about it in that ticket, when the ticket would close, then it stays open and says which test is gone

Scope: `crates/frob-tests/**`, `crates/frob-evidence/**`

**FN16 - Closing knows which failing test reaches which ticket** `01MANH39V8VT843QNYZ5EVGTB4`<br>
3 points - task - [FL6](01-design.md#fl6) - needs A9JS95F - parent `01MAMTB76B4XGMP317ZCTG18WY`

Check S4 asks a graph, but every caller passes `NoGraph` (crates/frob-evidence/src/commit/tie.rs), so one failing test holds up every ticket of the run. `frob-tests` has the graph.

- [ ] Given a red run and a ticket that no failing test reaches, when the results are fetched, then the ticket closes and the record names the run
- [ ] Given a link the graph cannot follow, when the ticket would close, then it stays open and says which test and why
- [ ] Given a run without a complete list of results from both systems, then it closes nothing
- [ ] Given a revert of a closed ticket, when it lands, then the ticket is open again

Scope: `crates/frob-evidence/**`, `crates/frob-tests/**`

### Step 5. Limit and search

**FN12 - Untested limit, and a status that says landed, tested and red** `01MANH3AJZRAP8B8BGHY418002`<br>
5 points - task - [FL7](01-design.md#fl7) - needs FN07, A9JS95F - parent `01M4GRTA9XBJCM2RY98HWZXYC7`

`[land] untested_max` counts the landed tickets that change code and are not in the newest tested commit. It starts to count with the first green full run. The words come from tests with readers: landed, tests pending, tested up to, untested limit, "you may build on them".

- [ ] Given 24 untested tickets and a limit of 24, when an ordinary ticket lands, then it is refused with `E-LAND-WAITS limit`, which names the running full run. A repair and a revert land
- [ ] 0 switches the limit off. Its value on the base decides, not the one in the ticket
- [ ] `frob status --view landing` prints the block shown in FL7, and `--json` has the same facts
- [ ] The first full run that holds the repair is still red for the same test: ordinary tickets are refused with `E-LAND-WAITS repair-failed` until a run is green

Scope: `crates/frob-land/**`, `crates/frob/**`

**FN13 - Search for the ticket behind a red full run** `01MANH3B9WRKY7XYEA1ZWS7PY0`<br>
5 points - task - [FL7](01-design.md#fl7) - needs FN07, A9JS95F - parent `01M4Z1KTKEVF53GWM6ZN7PFN4Q`

`find_culprit` (crates/frob-release/src/culprit.rs) gives the range. The failing test then runs alone at each untested ticket it can reach.

- [ ] Given a test that broke with the third of five tickets, when the search ends, then it names that ticket, after one round of at most 12 small jobs
- [ ] Given a test that fails everywhere or nowhere, when the search ends, then it says "cause not found" and lists who comes into question
- [ ] Time limits, command timing and tests that passed on the second try are never blamed
- [ ] The result is a comment on the ticket and a line in `frob status --view landing`

Scope: `.github/workflows/**`, `crates/frob-release/**`, `crates/frob-land/**`

## 2. Change

**FR01** `01MA66P7P10ZVZVHKD7TTT7E5Z` Train as the only landing path with pipelined CI (throughput c4)<br>
8 points; needs FN04 and F48 of the plan [open points](../open-points-2026-12/05-tickets.md)<br>
New title: **`frob land` remembers nothing: each call looks, takes the next step and returns**<br>
Comment: The batch no longer checks on the PC and no longer waits for or searches after a red run; FN13 does the search.
How one call follows the other: [FL30](../open-points-2026-12/04-frob.md#fl30).

Take out: the old criterion about the only landing path, the fast gate and bisecting.

Add, among others (the ledger has them all):

- [ ] Given four green tries, when `frob land` is called until it says `ok`, then there was one batch branch, one start of the quick checks, and `dev-next` stands on exactly the checked commit
- [ ] Given an error in a file that one ticket changed, when the batch is red, then that ticket goes back and the rest starts again without a question
- [ ] Given somebody else landed meanwhile, when the push is refused, then the batch is built again on the new tip
- [ ] Nothing is compiled on the PC

**FR02** `01MAMTBSRH0XM7FZAM6A9JS95F` EC15: CI: upload the manifest on every run (never failing the job), `frob test fetch`, the comparison in `remote refresh`<br>
priority high<br>
Comment: First of the evidence tickets now: everything in FL6 waits for it. (Slice EC15.)

Add:

- [ ] Given a red run, when it ends, then the results of both systems can still be fetched
- [ ] Given a green run on commit X, when the results are fetched once, then every landed ticket up to X that waits for a measured record has it

**FR03** `01MAMTBS2DWCGD9Y81QJD9KGJA` EC14: Train: `--defer`, one run per candidate, resolve members, red by test name, the `regression.patch` check<br>
points 5 -> 3; needs A9JS95F<br>
Comment: The local run of the batch goes (section 5.5 step 3 and decision 12 of evidence-classes.md change). `--defer` stays: what it leaves open is filled from the full run. (Slice EC14.)

**FR04** `01MAMTBV3EHK0M7BXC04GN181M` EC17: Scheduled audit: `frob test prove --audit`, the workflow, `E-DOCTOR-REGRESSION-UNPROVEN`<br>
needs FN10<br>
Comment: The sample also takes tickets that were proven together by FN10, and repeats them one by one. (Slice EC17.)

**FR05** `01M7EXR4X8H44TET3PD47XN44N` land/CI parity manifest<br>
points 5 -> 2; needs FN07<br>
New title: **Every check has one place: before landing, after landing, slow lane**<br>
Comment: The question is no longer "does landing run what CI runs" but "where does this check run".

Take out: "A CI step with no land mapping fails the test".

Add:

- [ ] A CI step without a place fails the test, and the table in build-test-ci.md is written from the same list

**FR06** `01MA35S68CVW5GN5JF1V2F3AGK` Documented fix-forward lane for a red base so tickets touching only files named in the red CI job land without --override-base-ci (lithos ...<br>
needs FN12<br>
Comment: Solved by the rule that repairs always land, on every branch ([FL30](../open-points-2026-12/04-frob.md#fl30)). The ticket is merged into F49 of the plan open points.

**FR07** `01MA66P0FFJ4QCNA6JH0P0JKSZ` CI: nextest retries and flaky list (throughput a6)<br>
priority high<br>
Comment: Can be done today.

Add:

- [ ] A test that passed only on the second try gets one ticket with an owner, not one per run

**FR08** `01MA2Z3E50NFKXH6Y9Q6P66K5V` drift lock DL6: batch ack with --reviewed-set, --ticket and DRIFT007, --revoke<br>
priority high<br>
Comment: 125 commits since 10 December were single acks, 117 of them for one symbol.

Add:

- [ ] Given 12 reviewed symbols of a ticket, when the ack runs once, then there is one commit and it names the reviewed list

**FR09** `01MA66P51DS0M8GDRG18E4NFRH` Gen bootstrap placeholder for missing embedded pages (throughput b5)<br>
priority high<br>
Comment: The quick checks write the generated pages, so a ticket that adds a rule must compile before its page exists.

**FR10** `01M9NEQQPG1Q5EFZV5TH4C0KCZ` An agent can mute a whole rule with baseline adopt or a hand-added table, and land with --no-evidence<br>
priority high<br>
Comment: The quick checks count a new baseline row or a muted rule as a new error (FL8). Without this ticket that is the way around them.

**FR11** `01MA66P6TDCTT2W7823PM4ABKW` Incremental frob check by content digest (throughput c1)<br>
priority low<br>
Comment: With the pinned checker a warm self-check takes 34 to 51 seconds. Take this up only if that is too slow in daily use.

**FR12** `01M7ETJ4RPWVC8YFEKGN1AQZA7` frob check: bring warm check time down (58s median vs 2s goal); build repo-rule cache<br>
priority low<br>
Comment: As PM4ABKW.

**FR13** `01M9NQG979GZFSHET6B8DW10TW` grimble check recomputes the whole repo after a one-line edit (no incremental analysis)<br>
priority low<br>
Comment: As PM4ABKW.

**FR14** `01MA66NZCT8VCCSF32VA6JDXAX` Build: rust-lld linker on Windows (throughput a5)<br>
Comment: Measure on GitHub's Windows machine, not on the PC: compiling takes 5 to 13 minutes in each part of the full run, and that is what everybody waits for now.

**FR15** `01M9ZZS1WERF9QQRVKG3TAJJPB` build speed: measure rust-lld on Windows, dev-profile debug level and path-stable target dirs; sccache hits only 30-45% because workspace ...<br>
priority low<br>
Comment: The PC builds one crate at a time now, so this matters less. What is left for GitHub is A6JDXAX.

**FR16** `01M9X0E3P60FDXNYJATQ4FHXJW` ci: measure compile vs test time, slowest 30 tests, cache hit rates; rank speedups<br>
points 3 -> 1<br>
Comment: Mostly answered in 03-evidence.md (compile and test time, cache hits). Left: the slowest 30 tests.

**FR17** `01M4GRTA9XBJCM2RY98HWZXYC7` Fast lands: testmon-style affected-cone checks at land, full check and suite on CI, red CI stops the line, automatic culprit finding<br>
New title: **Fast lands: quick checks before landing, all tests after it in batches; red has an owner, a deadline and a limit**<br>
Comment: Epic. The new title says what replaces "red CI stops the line", if the owner agrees (question 1).

**FR18** `01M4Z1KTKEVF53GWM6ZN7PFN4Q` Land train: batch ready tickets into one rolled-up candidate, check once, bisect (group testing) on failure<br>
Comment: Epic. A static error names its file, so nobody halves a batch to find it. The search is only for broken tests: FN13.

**FR19** `01MAMTBVSQM1YMG06YVNHFBP7T` EC18: Tutorial steps, agent brief, walk-test rows, edits to the sibling design pages<br>
Comment: The agent brief says: nobody runs a test in order to close a ticket. (Slice EC18.)

## 3. Close

| Ticket | Title | Why |
|---|---|---|
| `01M9NENH2AD4QA0X3P0FEY9VDS` | frob land runs the affected tests on the merged tree and refuses when one fails | Replaced by FN04 and FN07. One batch reaches 75% of all tests (median), so running only the reached ones saves little, and it would bring the heavy build back to the PC. Its last criterion moved to FN03. |
| `01M7EXQXVGH1K278D3HX33ET2X` | ci-job evidence provider with a pending state | EC15 (A9JS95F) does this: a record waits as `unmeasured` until CI's results fill it. |
| `01MA66P5YP467GPCAJ28H64S4D` | CI: profile budget run hourly, coverage on every push (throughput b6) | Part of FN08. |
| `01MA66WPWMZR9MR5T1GV8R4CDY` | Investigate low sccache hit rate across builder worktrees | Answered. On the PC the paths of each worktree are part of the cache key, so folders with fixed paths help (AERHPJW). On GitHub 84 to 96% hit when runs follow closely; the store is full and throws the rest out (FN09). |
| `01MA66P43GP7WG3Q2AQV8N7WE0` | CI: shard Windows nextest from one archive (throughput b4) | Same as 3YTQN6P, which is built. |
| `01M9X0E4GJ78EFJZM37NV5AHEM` | ci: nextest partition/sharding across runners | Same as 3YTQN6P, which is built. |
| `01M8MZASEPEK67JTZB8E5CPFTW` | grimble-bind term_cache test is flaky: process-wide adapter_folds counter is ... | Same as PJYN7BG. |
| `01M9X0E4WYGQ3CGZK3WY2BMZGN` | ci: frob check takes 12 minutes, find a cache or cone selection speedup | **later:** when FN05 has landed, which solves it |
| `01MA2Z11W6XPKZA3J8KBGJZZQT` | ticket doctor --ratchet takes minutes in a debug build: speed it up or run it ... | **later:** when FN05 has landed, which solves it |

## 4. Built, but still open

The commit is on the branch and names the ticket. Check the criteria, then close; `frob ticket backfill` (EC10, built) writes the record of the commit.

| Ticket | Title | Commit | On |
|---|---|---|---|
| `01MA66NXN7WRFH5J4CWYP1JAN0` | CI: ticket doctor out of required checks (throughput a2) | `06d3c3dfcc4` | dev-next |
| `01MA66P18EYMJEN7QTANAPCWE9` | gob-dev: ci --fast --since pre-push gate (throughput b1/a1) | `455638ffcf5` | dev-next |
| `01MA66P27SS4Q1GWMRS9HBWCYH` | Evidence reuse across tickets at the same head (throughput b2) | `3f54aaed7f9` | dev-next |
| `01MA6VJJBAC2PSPPKKQAERHPJW` | Throughput a3: persistent builder target-dir slots so builders reuse artifacts instead of ... | `84ed2cfe969` | dev-next |
| `01MAMTBFS5A87D0J5YXF6ZD24X` | EC1: Evidence class: derive it from a record, read provider `commit`, print it per ... | `6e2f452b4d1` | dev-next |
| `01MAMTBGK3DYJY0179CC5P70VP` | EC2: Provider `commit`: `evidence add --provider commit`, checks L1 and L2, the ... | `1fe54376fe6` | dev-next |
| `01MAMTBHDXRDBZDGGVS182S5BY` | EC3: Provider `commit`: scope and substantive lines (L3), survival and revert detection ... | `5bf5c781ffc` | dev-next |
| `01MAMTBJ8H9FENRB8E0AP6H2TT` | EC4: Reviewer attestation: `evidence add --provider attestation --review` through ... | `81132adf390` | dev-next |
| `01MAMTBJY0NAWRXJKN6Y06DS7C` | EC5: Floors: `[pm.evidence] landed_max_points`, the floor table, monotone type and ... | `7ac5a213066` | dev-next |
| `01MAMTBKKAD7FFY0ZH8SVSH6NS` | EC6: Host land writes the `commit` record and closes what the floors allow | `5d99c904e6b` | dev-next |
| `01MAMTBM969N4SD4CW62M8SCPG` | EC7: Tie to the change: M2, M3 and M4 as static checks at add, close and land | `39a2824e5e7` | dev-next |
| `01MAMTBMZ7ATAJJD0T98KCBY15` | EC8: Run summary: the manifest, `frob test record` and `frob test show`; `frob test run` ... | `ce41bc6f264` | dev-next |
| `01MAMTBNNEKD7BRJSB81G4J6DE` | EC9: `evidence add --from-summary`: S1 to S5 and the `[summary]` block | `8e342db3654` | dev-next |
| `01MAMTBPBH9BR9BS8E8VJ24QYR` | EC10: `frob ticket backfill` and the `frob next` backlog line | `a1ff139eab3` | dev-next |
| `01MAMDVNBM4YR0RMFHMHWP86MJ` | sccache for the dist archive and wheel builds on Linux and Windows | `f99b0db7294` | experimental only: closes after FN02 |
| `01MAMDVNQRWTR4EEX5KE0REMPX` | dev-artifacts builds start in parallel with the test jobs; publishing still waits for ... | `278870bb5b1` | experimental only: closes after FN02 |
| `01MAMDVMXA0BKA27CTNHWHVEGK` | macOS build, wheel and publish jobs run from a separate workflow_run workflow so they ... | `5d19977e005` | experimental only: closes after FN02 |
| `01MAMDVP4VPZHZ8W41W3YTQN6P` | Shard the Windows nextest run into partitions | `92828b9f9a1` | experimental only: closes after FN02 |

## 5. Text for the procedures

Two procedures outside the repository steer the coordinator and the builders. They belong to the owner, who agreed to this text on 25 December 2026. The two files are not changed yet.

**Until the quick checks exist (step 2)** builders leave out the full suites. The coordinator runs three things on the batch before the push, on the PC: `cargo dev ci --step fmt`, `cargo dev ci --step typos` and `cargo clippy -p <touched crates>`. After the push to `dev-next` the same commit goes to `experimental`, as today, so that the present CI runs.
**Until the full run is on `dev-next` (step 3)** there is no limit on untested tickets.

### Landing (replaces steps 1 to 8)

```
1. Fetch. Untested tickets that change code (24 or more: only repairs and reverts land):
   frob status --view landing, or until it exists:
   git log --format=%B origin/experimental..origin/dev-next -- crates | grep -oE '01[0-9A-HJKMNP-TV-Z]{24}' | sort -u | wc -l
2. Take every try whose quick checks are green, at most 8. A repair goes alone and first; nothing else lands while it is checked.
   Accepts, grants and model changes need a SEPARATE reviewer first, as before.
3. One ticket, and dev-next has not moved since its try: its checked commit lands as it is. Go to 6.
4. Otherwise: new branch batch/<MMDD-HHMM> from origin/dev-next; cherry-pick the commits of each ticket, without the "chore: generated files" ones
   (conflict in frob.lock: keep the rows of both); push it;
   gh workflow run quick.yml --ref dev-next -f branch=batch/<MMDD-HHMM>; wait for it once, at most 10 minutes, then once more.
   A repair also names the test that failed: -f tests=<crate>::<test>
5. Red: an error names a file. The ticket that changed it goes back to its builder with the error lines; start again from 4 with the rest.
   No ticket changed it, or two did: start the quick checks for each ticket alone, on the new dev-next, four at a time.
   All green alone: land the first, check the others again on top of it.
6. Attribution gate, must print 0: git log origin/dev-next..<commit> --format=%B | grep -ci "co-authored\|generated with\|claude-session"
7. git push origin <commit>:refs/heads/dev-next       Only a commit with the mark "quick checks". Never with force.
   Refused: somebody else landed. Fetch and go to 4.
8. Move experimental to the newest commit of dev-next that has the mark "all tests", if there is a newer one. main only by the release procedure.
9. A full run is red: read which ticket it names. If you landed that ticket, push a repair within 30 minutes or revert it, and open the ticket again.
   The repair did not help: only repairs and reverts land until a run is green.
   A timing or time-limit failure, or a test that passed on the second try: open a ticket, change nothing else.
```

### Builder brief (replaces "Environment" and "Limits", and the line "do not push")

```
Build folder: your slot from [worktree] target_slots. Do not make a new one, do not delete it.
On the PC you may run: cargo check -p <your crate>, and single tests you wrote. One cargo at a time on the whole machine.
Never on the PC: a whole suite, clippy, rustdoc, cargo dev gen, a self-check built from source, frob test prove.
Leave out of your commits: docs/README.md, the rule and CLI pages, docs/schemas, the embedded copies. The checks write them.
  Exceptions: src/rules/mod.rs, because nothing compiles without it, and frob.lock: ack what you changed, once, in your last commit.
When you are done: git fetch, git rebase origin/dev-next, then
  git push --force origin HEAD:refs/heads/try/<HANDLE>     the only branch you may push. The run adds a commit to it, so force is needed
  gh workflow run quick.yml --ref dev-next -f branch=try/<HANDLE>
  gh run watch <id> --exit-status --compact                one blocking wait of at most 10 minutes, then once more
Red: fix the lines it prints, push, start it again. Red a second time after that: stop and report the lines.
Do not mute a rule, add a baseline row, delete or skip a test to get through. That counts as red.
Report: ticket, commit, what the last run said, what you did not check.
```
