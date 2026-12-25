# Evidence classes: how a criterion was shown, the bug regression rule and run summaries

> **Status:** draft | **Owner:** frob | **Decisions:** none (proposal for owner review; section 12 lists the defaults taken) | **Audience:** contributor

One purpose: let a ticket whose work is already on the base close honestly and cheaply, without
replaying `frob work` and without `--no-evidence`. Three parts: record **how** each acceptance
criterion was shown (its evidence class) and ask a minimum class per ticket; make a bug name its
regression test and check that the test detects the bug; let one test run per commit (a run
summary) serve every ticket landed in it. It starts from the coordinator's draft (four classes per
criterion, a `commit` provider, floors by type and points, doctor shares) and changes it where
section 12 says. Builds on [tickets.md](tickets.md) sections 6 and 7,
[pm-and-releases.md](pm-and-releases.md) section 4, [throughput.md](../shared/throughput.md) rows 4,
7, b2 and b3, [build-test-ci.md](../shared/build-test-ci.md) "Fast lands (land train)" and
[independent-approval.md](../grimble/independent-approval.md) (IA).

Provenance: written 2026-12-24 against `origin/dev-next` b3df554a65, docs only; nothing was built
or run. Statements about today's behaviour were read in the code named beside them. Numbers marked
[M] are measured in throughput.md; [E] are estimates.

## 1. Goals and non-goals

Goals:

- G1. Work that is on the base closes without a lease and without a test run made only for the close.
- G2. Every closed criterion says which kind of evidence closed it, in `ticket show`, the brief, the
  rendered ticket page and the doctor's shares. A weak close is visible, counted and capped.
- G3. Cheap attacks on each class are refused by a mechanical check; what is left is written down (6).
- G4. A bug closes only with a named regression test that fails without the fix and passes with it,
  or with a reviewed waiver that says why no test is feasible.
- G5. A train of n tickets costs one test run, and each ticket still names the tests that show its criteria.

Non-goals: proving a criterion true (the tool reports that no known defeater applies, as
grimble/evidence-foundations.md says of itself); signed provenance (IA assurance `key`); grimble's
evidence strength for model promises; milestone exit criteria (same record format, no floors yet);
any new daemon; any new gate on the required CI path (the manifest upload of EC15 never fails a job).

## 2. Today (read in code)

| Fact | Where |
|---|---|
| The guard `has_evidence` asks task, bug, security, story, incident and invariant for one measured, non-failing record, or `--no-evidence --reason` | `frob-evidence/src/guard.rs` |
| `criteria_evidenced` asks every criterion for a passing record. The newest record per criterion decides, whatever its provider. A Given/When/Then criterion refuses a `command` or `file` record that executed no test | `frob-ledger/src/fold.rs` `bind_acceptance`, `frob-evidence/src/done.rs` |
| A base commit that names a ticket (`Frob-Ticket:` trailer, `ticket <ULID>` in the message, an added `changelog.d/<ULID>.*.md`, or an equal patch fingerprint) gets a `land` event from `frob remote refresh`. The close that follows is refused by the guards and leaves a comment | `frob-land/src/hostland.rs`, `named.rs` |
| A passing test-runner run is shared by every ticket at the same tree (key: tree, provider, ref, toolchain) | `frob-evidence/src/reuse.rs` |
| The land check and the train's union check run rules and tool stages (fmt, clippy, gen, deny, shear, typos). Neither runs a test. Tests reach the ledger only through `frob test run` and `ticket evidence add`; CI runs them in `cargo dev ci --step nextest` and uploads the junit report only on failure | `frob.toml` `[[check.tool]]`, `.github/workflows/ci.yml` |
| "A bug needs a repro that fails at the parent commit" is stated in tickets.md 3 and 6 and is not built | no code |
| An attestation needs a listed human at a TTY. A reviewer agent may sign ack and grant rows through `gob-review`, not attestations | `frob-evidence/src/attestation.rs`, `gob-review` |

Consequences [M]: 362 comments read "host-land: landed at ... but not closed: E-EVIDENCE-MISSING";
28 of 100 sampled evidence records are `git merge-base --is-ancestor` commands written only to pass
the guard; 44% of nextest records repeat a suite at the same head; every one is a whole package.

## 3. Classes

### 3.1 The four classes

The class is a pure function of a record (its provider and the blocks of 3.4). No flag sets it.

| Class | Rank | It says | Records |
|---|---|---|---|
| `measured` | 3 | named tests tied to the change executed and passed on a tree that holds the change | a test-runner record (`nextest`, `pytest`, `vitest`, `jest`, `dotnet`, `unity`), from an own run or selected from a run summary (5); a `command` record with an executed-test count from `[evidence] report_fields` |
| `attested` | 2 | a listed principal who is not an author of the change judged the criterion and cited what the judgement rests on | `attestation` |
| `landed` | 1 | the change that names the ticket is on the base, in scope and still there. Nothing about behaviour | the new provider `commit`; also today's `file` records and `command` records that executed no test (a file exists, a tool exited 0) |
| `waived` | 0 | nothing was shown; a reason was recorded | the `evidence-bypass` event (`--no-evidence --reason`), per ticket |

Against the draft (section 12, rows 1 to 3): `attested` ranks above `landed`; `landed` also holds
exit-code-only `command` records, so the 28 manufactured records stop counting as measured; and the
record's `status` keeps its meaning (the provider's check ran) while the class says what kind of
check it was.

### 3.2 Admission checks

Each check runs at `ticket evidence add`. Those marked (S) are static and run again at close and
land against the base tip, because the ticket's diff and the base both move.

**`landed`**: `frob ticket evidence add T --provider commit [--ref OID]... --accepts N`. With no
`--ref` the commits are the one in the ticket's `land` event plus every base commit that names it.

| # | Check | Refusal |
|---|---|---|
| L1 on the base (S) | OID is an ancestor of the base tip. If it is not (a squash, a cherry-pick), the base commit that names the ticket and has the same patch fingerprint (`hostland::patch_fingerprint`: added and removed lines, whitespace squeezed) is taken and both ids are stored | `E-EVIDENCE-COMMIT-NOT-ON-BASE` |
| L2 names the ticket | the commit names the ticket in one of the shapes `named::scan` reads, or is the commit of its `land` event. A merge is read as its first-parent diff | `E-EVIDENCE-COMMIT-UNNAMED` |
| L3 in scope, substantive (S) | the diff has a substantive added line inside the ticket's `scope` globs: not blank, not comment-only, not in a generated file, a lock file, `changelog.d/` or the ledger. A criterion that quotes a tracked path or a resolvable symbol in backticks needs that file in the diff. A ticket without scope is admitted and shown as `scope: none` | `E-EVIDENCE-COMMIT-OFF-SCOPE` |
| L4 still there (S) | at least half of those lines are in the base tip's tree, per file with renames followed (the line sets of `hunk_presence`), and no later base commit says `This reverts commit <OID>` | `E-EVIDENCE-COMMIT-GONE` |
| L5 shape | never meets a Given/When/Then or numeric criterion (3.3). A commit named by several tickets is admitted for each and shown as shared | `E-DONE-CLASS-LOW` at close |

**`measured`**: own runs as today, or `--from-summary` (5.4).

| # | Check | Refusal |
|---|---|---|
| M1 executed | at least one test executed, by name; a pass over zero tests never counts | built (`E-EVIDENCE-NOT-EXECUTED`, `satisfies_close`) |
| M2 tied to the change (S) | for each criterion, one executed test is (a) defined in lines the ticket's diff added or changed, or (b) reaches a symbol the diff touched in the `frob-tests` selection graph, or (c) carries a `frob:tests` directive naming a symbol or file the diff touched. Where the graph has no answer (Go, Java, C, C++, an unresolved edge) only (a) and (c) count: unknown fails closed | `E-EVIDENCE-UNRELATED` |
| M3 narrow | a record over more than `max_tests_per_criterion` tests meets M2 only through (a) or (c); a summary selection names tests exactly | `E-EVIDENCE-UNRELATED` |
| M4 on the landed tree (S) | `head` (or the summary's commit) is on the base and holds the ticket's commits. A `head` off the base (a rebase, a cherry-pick) is admitted only when the ticket's patch fingerprint at `head` equals that of its base commits, shown as `patch-equal`; otherwise bind from a summary | `E-EVIDENCE-STALE-HEAD` (today a warning) |
| M5 no downgrade | the newest record per criterion decides (built). A `landed` or `attested` record never overrides a failing measured record of the same criterion; only a measured pass or the waiver clears it | `E-DONE-CLASS-LOW` |

**`attested`**: `--provider attestation --statement TEXT --fact F... --accepts N`, at a TTY for a
human (built) or with `--review` for the listed reviewer agent.

| # | Check | Refusal |
|---|---|---|
| A1 independent | the attester is not an author of any commit of the ticket (`gob_review::authors_of`: authors, committers and author trailers of the files it touched, plus whoever runs the command; an author that cannot be shown refuses) | built (`E-APPROVE-SELF`, `E-REVIEW-AUTHOR-UNKNOWN`) |
| A2 listed at the base | a human in `[evidence] attesters`, or the `[review] reviewer` listed in `[evidence] reviewer_agents`, both read from the base ref. frob launches the reviewer through `gob_review::run_review`; no flag names the principal | built (`E-ATTEST-NOT-HUMAN`, `E-REVIEW-NO-RUNNER`) |
| A3 packet | the reviewer reads a packet frob builds from git objects: the criterion (quoted author data), the diff of the ticket's base commits, the records so far, a read-only checkout. For a ticket that changes code L1 to L4 must hold first | the L codes |
| A4 verdict | per criterion `holds = yes, no or cannot-tell` with a cite (file, line, quoted text) checked byte for byte. Anything but `yes` writes no passing record and is sticky for that diff and criterion (IA 5.3) | built (`E-REVIEW-REJECTED`, `E-REVIEW-VERDICT-VOID`) |
| A5 shape | never meets a numeric criterion. A reviewer-agent attestation never stands in for `measured`; a human one still may on a non-numeric criterion (today's rule, tickets.md 6) | `E-DONE-CLASS-LOW` |

**`waived`**: `ticket close` or `land` with `--no-evidence --reason TEXT`.

| # | Check | Refusal |
|---|---|---|
| W1 reason | passes the check review reasons already pass (`gob_lock::review`: long enough, not made of stock phrases) | `E-EVIDENCE-WAIVER-REASON` |
| W2 reviewed | a type in `waiver_review` needs an independent verdict on the waiver (4.4) | `E-DONE-WAIVER-UNREVIEWED` |
| W3 counted | every waiver is in the class shares; above `max_waived_share` PM053 fires | PM053 |
| W4 limits kept | never excuses `E-DONE-NO-CRITERIA` or a quality objective's target (PM025) | built |

### 3.3 Floors

`criteria_evidenced` refuses a criterion whose class is under its floor (`E-DONE-CLASS-LOW`, naming
the criterion, its class, its floor and the cheapest command that reaches the floor).

| Ticket | free-form criterion | Given/When/Then criterion | numeric criterion |
|---|---|---|---|
| bug, incident, security | measured | measured | measured |
| story; task or invariant above `landed_max_points`, or unpointed | attested | measured | measured |
| task or invariant at or under `landed_max_points` (default 2) | landed | attested | measured |
| chore, docs, epic, custom | landed | landed | measured |

- **Numeric**: the criterion states a comparison with a number (`<=`, `>=`, `<`, `>`, "at most",
  "at least", "within", a percentage), or the ticket is a quality objective (PM025). Only a
  measurement answers a number.
- **Monotone**: the floor uses the strictest type and the largest points the ticket has had since it
  left triage, read from its `field` events. Retyping a bug as a chore, or re-pointing 5 to 2 after
  work started, lowers nothing.
- `waived` meets no floor; it is the audited exit for the whole ticket, as today. `has_evidence` is
  unchanged: a `commit` record satisfies it. A `--no-land` close has no base commit and so no
  `landed` class.
- The bug rule (4) is asked on top of the floor.

### 3.4 Record format

Additive: one new provider value and three optional blocks on the existing `evidence` event.

```toml
provider = "commit"        # landed. status = "measured" says the checks ran; passed is their verdict
ref      = "8f3c2a..."     # the base commit, after L1
digest   = "<patch fingerprint>"
[commit]                   # named_by: trailer, message, fragment or land-event; cited: only when L1 substituted
named_by = "message"
cited = "77aa01..."
scope_lines = 41           # substantive added lines in scope, and how many were on the base tip when recorded
surviving = 41
paths = ["crates/frob-land/src/land.rs"]
```

```toml
provider = "nextest"       # measured from a run summary: the provider stays the runner
ref      = "test(=land::sweeps_removing) | test(=land::retries_delete)"
head     = "<the summary's commit>"   # tests, test_count and tests_digest as today: the selected names
[summary]                  # source: local, train or ci; run: the train run id, or the CI run id and job
digest = "<blake3 of the manifest>"
at = { commit = "...", tree = "...", suite = "nextest:ci", platform = "x86_64-pc-windows-msvc" }
source = "train"
run = "<id>"
[regression]               # on a measured record of a bug (section 4); tier: fails-before or added
test = "frob-land::it land::sweeps_removing"
tier = "fails-before"
patch = "<fingerprint of the reverted non-test hunks>"
before = { outcome = "failed", tree = "<oid>", digest = "<transcript digest>", runs = 1, failed = 1 }
```

Old binaries: `EvidenceRecord` ignores unknown keys and the ledger fold reads only `status` and
`passed`, so the blocks are invisible to them. The provider value `commit` is the one reader-visible
change (an older `frob-evidence` refuses to list such a record); EC1 ships the reader before EC2
ships the writer.

### 3.5 Display and doctor

`ticket show`, the brief (`--format md`), the rendered ticket page and the done report print each
criterion with its class and deciding record; a criterion under its floor shows the floor:

```
1. [measured] Given a .removing leftover, when land runs, then it is swept   nextest, 2 tests, summary 3f2a91 (train) @ 65c52a2
2. [landed]   free-form: the retry bound is documented                       commit 65c52a2, 12 lines in scope, 12 surviving
3. [attested] free-form: the refusal text names the next command             [attested by agent:independent-reviewer: "..."]
regression: land::sweeps_removing fails-before (before: failed, tip: passed)
```

`frob ticket doctor --evidence` reports, over leased closes in the window and over backfilled closes
apart: the share of tickets by weakest criterion class and by type; regression tiers (`fails-before`,
`added` with its fallback reason, waived by kind); summaries and how many tickets bound each; tests
cited by more than five tickets; commits shared by several tickets; audit replays and their results.

## 4. The bug rule

### 4.1 Rule

A ticket whose type is in `regression_types` (default bug and incident) closes `fixed` or `done`
only when a measured record offered for one of its criteria carries a `[regression]` block that names
one test by its exact id, at the tier `[pm.evidence] regression` asks (default `fails-before`).
Otherwise `E-DONE-REGRESSION-MISSING`. The author says "here is the regression test"; frob checks it.

| Tier | Checked | Cost |
|---|---|---|
| `fails-before` | the named test fails on the **before tree** and passes on the tip | two incremental builds of one test binary |
| `added` | the test's lines are added or changed by the ticket's diff (a new test file counts) and it passes on the tip | none, static |

### 4.2 The before tree

The before tree is the tip (the ticket branch tip under a lease; the base tip for work already
landed) with the ticket's non-test hunks reverse-applied. The ticket's diff is `merge-base..tip` of
its branch, or the union of its base commits (L1, L2). A hunk is a test hunk when it lies inside a
test item of the `frob-tests` catalogue (a `#[test]` function, a `tests` module, a test file); the
diff is taken with no context lines so an inline unit test splits from the code it tests. For a
one-commit fix this tree is the parent plus the test. It is chosen over a checkout of the parent
because it needs no historical build, uses the diff and not a hash (so it survives squash and
cherry-pick), and works for a bug fixed months ago.

| Before run | Result |
|---|---|
| `failed`: the test executed and failed | tier `fails-before` |
| `passed` | refused, `E-EVIDENCE-REGRESSION-PASSES-BEFORE`: the test does not detect the bug. No fallback |
| `build-failed`, `revert-conflict`, `test-missing` | the before tree cannot be measured. With `regression_fallback = "added"` (default) the record is written at tier `added` with the outcome kept, if the static check holds (`E-EVIDENCE-REGRESSION-NOT-IN-DIFF` if not); with `"none"` only 4.4 is left |
| nothing to revert (the diff has no non-test hunk) | `E-EVIDENCE-REGRESSION-NO-FIX`: retype the ticket, or 4.4 |

`--repeat N` (at most 20) serves an intermittent bug: the before tree must fail at least once and the
tip must pass N of N.

### 4.3 Where it runs, and what it costs

**On demand, in the author's process**: `frob test prove T --test ID [--accepts N] [--repeat N]`.
frob builds the before tree from git objects in a persistent checkout
`<common>/frob/prove-checkout` with its own target directory (kept between runs, as the train
checkout is, so cargo fingerprints stay valid), runs the one test through the provider, restores the
tree, runs the test at the tip (or takes the tip half from a run summary) and appends one record.
The author supplies a test id and nothing else. Cost [E]: 1 to 6 minutes per bug (local builds are
29 s at the median and 179 s at p90 [M]), paid once per (patch, test, toolchain).

**Not in the train.** The driver holds `land.lock`; n reverted builds under it would stall every
land. The train checks that the block exists and that `regression.patch` still equals the
fingerprint of the member's non-test hunks (a fix edited after proving is proved again:
`E-EVIDENCE-REGRESSION-STALE`) and takes the tip half from its own run (5.5).

**Not on the required CI path.** That is a cold build per bug behind a 40 to 60 minute round trip
[M], and a required step that reds on ledger state is what throughput.md a2 removes. A scheduled job
replays a sample instead: `frob test prove --audit` re-runs `audit_sample` (default 5) recent
`fails-before` records on a clean runner, and for as many non-bug measured records asks the same
question (does the named test fail with the ticket's hunks reverted?). A replay that disagrees is
`E-DOCTOR-REGRESSION-UNPROVEN` in `ticket doctor`. It reports; the tool reopens nothing.

### 4.4 When no automated test is feasible

`frob ticket close T --outcome fixed --no-regression KIND --reason TEXT` (also on `land`), KIND one
of `ci`, `infra`, `docs`, `flaky`, `environment`, `external`, `not-reproducible`. It is recorded as
an `evidence-bypass` event with `scope = "regression"`, the kind, the reason and the verdict digest,
and it needs an independent verdict through the IA approval path (new subject class `waiver`, tier
`review`; `human` for security). Required reviewer questions: is the kind right; what was done
instead (a manual repro, a CI run URL, a monitor) and is it cited; is there a cheaper honest fix (a
test at another level). The waiver excuses the regression test only: the criteria keep their floor.
`--no-evidence` on a type in `waiver_review` needs the same verdict.

## 5. Run summaries

### 5.1 Which "summary testing"

Chosen reading: **one test run per commit is recorded once as a run summary, a manifest of every
test that ran with its outcome, and a ticket's measured evidence is a named selection from the
summary of a commit that holds its work.** A train commit carrying eight tickets has one run; each
ticket's record names its own tests in it. It removes the per-ticket run, which is the cost, and
keeps the per-ticket claim (which tests show which criterion), which is the part only the author
can supply.

Alternatives, briefly:

- **Batch verdict** ("the train was green, so every member is evidenced"). Cheapest, and it is
  `landed` with a green stamp: no criterion is tied to a test. Kept as a fact, never as a class.
- **A digest of each ticket's own run** (`tests_digest`, built). Honest; saves nothing in a batch.
- **A small suite of high-level "summary" tests cited by many tickets.** Orthogonal. The selection
  supports it, M2 still asks each ticket for a tie, and the doctor lists tests cited by many tickets.

### 5.2 The manifest

Text, one line per test, `OUTCOME<TAB>TEST-ID`, sorted by id; outcomes `pass`, `fail`, `skip`,
`flaky` (passed on a retry). Its blake3 is the summary digest. Identity: tree, suite, platform,
toolchain. A suite may be partial (a selected run); a selection can bind only what the manifest
lists. The full suite here is about 11,000 lines [M], under 1 MB [E], so the manifest is a blob in
`[evidence] store`, never in the ledger; each record's `[summary]` block carries the header. A
missing blob reads Unmeasured, never Failed, and that is not a finding on a terminal ticket (the
built rule of tickets.md 6).

Built in EC8 (`frob_evidence::summary`), the choices the design left open:

- **Manifest**: exactly the text above, a newline after every line; a tab or line break inside a test id becomes a space, an id reported twice keeps the outcome that binds least (`fail`, then `skip`, `flaky`, `pass`). A test id is the runner's own name (the ids in a record's `tests`); for a junit report it is `classname::name`, or the pytest node id when the report carries `file`. A skipped, xfailed or xpassed test is `skip`.
- **Header** (TOML, a named file in the store directory beside the blobs, `summary.<commit>.<source>.<suite>.<platform>.<all|part>`): `commit`, `tree`, `suite`, `platform` (`ARCH-OS`), `toolchain` (free text, `unknown` unless `--toolchain`), `source`, `digest`, `uri` of the manifest blob, `counts`, `partial`, `recorded_at`. EC9 copies `source` and `digest` into the record's `[summary]` block and reads a summary with `summary::find(store, commit)`, `summary::load(store, header)` (verified against the digest; a lost or altered blob is `Loaded::Unmeasured`) and `Manifest::get(id)`.
- **Partial runs**: a selected run is `partial = true` and is overlaid onto the partial summary stored under the same commit, source, suite and platform, so two ticket runs at one commit keep both; a whole-suite run is a separate summary and replaces the last one of its identity.
- **Dirty tree**: `frob test run` and `frob test record` (without `--commit`) write nothing while a tracked file differs from `HEAD`, since the manifest would claim a commit it was not measured on (`E-TESTS-SUMMARY-DIRTY` on `record`, a warning on `run`).
- **`frob test record`** always writes source `local`; `train` is written by the merge-train driver and `ci` only by `frob test fetch` after it verifies the run. **`frob test show`** lists the summaries at a commit and the tickets with a measured test record whose `head` is that commit; EC9's `[summary]` block adds the tickets bound by digest.

### 5.3 Sources

| Source | Written by | Trust |
|---|---|---|
| `local` | `frob test run` (touched set or `--all`); `frob test record --junit PATH` | the author's process, as every own-run record today |
| `train` | the train driver, one run per candidate under `land.lock`; the candidate oid is the landed oid (train invariant 1) | a process the member's author did not drive |
| `ci` | the CI job uploads the manifest per platform on every run, pass or fail. `frob test fetch --commit OID` downloads it through the `CiReader` of `frob-land` (`base_ci.rs`) and admits it only when the run's head sha is OID and its workflow and job match `[land] ci_required` | the forge's run identity; unreadable CI is Unresolved, never a pass |

### 5.4 Binding

`frob ticket evidence add T --provider nextest --ref FILTER --accepts N --from-summary [OID]` runs no
test. OID defaults to the newest summary whose commit holds the ticket's work.

| # | Check | Refusal |
|---|---|---|
| S1 | the summary's commit is on the base and holds the ticket's commits (M4) | `E-EVIDENCE-SUMMARY-MISSING`, `E-EVIDENCE-SUMMARY-STALE` |
| S2 | FILTER resolves to exact test ids, at most `max_tests_per_criterion`, each `pass` in the manifest. `flaky` is admitted and shown; `skip` never binds | `E-EVIDENCE-SUMMARY-TEST` |
| S3 | M2 holds for the selection | `E-EVIDENCE-UNRELATED` |
| S4 | no test that failed in the manifest reaches the ticket's diff. The run may be red elsewhere | `E-EVIDENCE-SUMMARY-RED` |
| S5 | the source is in `summary_sources` and the blob matches the digest | `E-EVIDENCE-SUMMARY-SOURCE` |

EC9 built this (`crates/frob-evidence/src/commit/bind.rs`). Choices the table leaves open:

- **FILTER grammar.** `test(=ID)` (exact; a nextest id also matches after its `binary-id `), `test(~PART)` and `test(PART)` (contains), a bare id (exact when the run lists it, else contains), joined by `|`, `or` or spaces. A regex, `&`, `and`, `not`, `package(..)` or any other function refuses with `E-EVIDENCE-SUMMARY-TEST`: a term the binder cannot resolve to names would guess, and unknown fails closed.
- **Candidate order.** With no OID the candidates are the stored summaries whose commit is on the base and holds the ticket's commits, newest commit first; within a commit the newest `recorded_at` first. The first that passes S5, S2 and S4 binds, so an older green summary is used when the newest is red or lacks the test; the refusal shown is the first one met.
- **S1** is strict: the summary's commit must descend from every commit naming the ticket (no patch-equal exception, unlike `--provider commit`). A ticket with no commit on the base cannot bind (`STALE`).
- **S4** at add time has no selection graph (`NoGraph`), so a failed test counts as reaching the diff unless it is shown unrelated: any failed test in the manifest refuses. A run red elsewhere binds from another green summary (`--from-summary OID`) or after the failure is fixed. Where a graph answers `false` the failure is admitted.
- **Record.** provider is the runner, ref the FILTER, `head` the summary's commit, tests the selected ids. The `[summary]` block holds `digest`, `at = {commit, tree, suite, platform}`, `source`, and `flaky` (the selected tests the run marked flaky; `evidence add` warns on them). `frob test show` lists a ticket bound by that block.
- **S3** is the existing tie check run on the record after it is built; `summary_sources` is read from the base ref's `frob.toml` (`[pm.evidence]`, default `local`, `train`, `ci`).

### 5.5 The train: one run for n tickets

1. The author declares instead of running: `ticket evidence add ... --defer` writes the record with
   `status = "unmeasured"`, which binds nothing (built rule). An own passing run is still accepted.
2. Enqueue admits a member whose every criterion has a passing record at its floor or a deferred one.
3. After the union check is green the driver runs tests once: the members' deferred filters plus the
   `frob test run --base` selection over the union diff. One manifest, source `train`.
4. Each member's deferred records are resolved against it (S1 to S5) and written as measured. A
   member with a named test that failed or did not run is red and evicted with the test names
   (`E-LAND-CHECK-RED`); no bisection is needed for it. The rest close in one `close_batch`.
5. CI later runs the whole suite on the pushed tip. `frob remote refresh` fetches that manifest and
   compares every record bound at a commit it holds; a bound test that failed there is
   `E-DOCTOR-SUMMARY-CONTRADICTED`.

Runs for a train of n tickets: one selected local run plus the CI run, against n own runs today (44%
of them duplicates [M]). The new cost is test time under the land lock, 1 to 5 minutes [E].

### 5.6 The backlog

`frob ticket backfill [T...] [--dry-run]`, for each open ticket with work on the base: record
`commit` evidence for the criteria `landed` may meet; for the others list the tests its commits
added or changed that pass in the newest summary holding them (candidates the author confirms with
`--accepts`); close what the floors allow; print what is left and why. One whole-suite run at the
base tip (`frob test run --all`, or CI's manifest) serves the whole backlog. `frob remote refresh`
also writes the `commit` record when it records a host land, so a small task that lands by
cherry-pick closes with nobody asking.

## 6. Game resistance

| Attack | Check | Residual |
|---|---|---|
| cite an unrelated commit as `landed` | L2, L3 | a commit that deliberately names the wrong ticket and edits its scope; visible in history and in the shared-commit count |
| a diff that only touches the path (whitespace, a comment, a rename) | L3 | one real but useless line. `landed` claims presence only, and only small tasks and free-form criteria accept it |
| the commit was reverted, or its lines rewritten away | L4 at add, close and land | a revert after the close: a new ticket, as with a measured record today |
| squash or cherry-pick changed the hash | L1 fingerprint; M4 `patch-equal`; the bug rule uses the diff, not a hash | a squash of several tickets is one commit shared by all; `landed` then shows only that it is present in each scope |
| a command that exits 0 (`git merge-base --is-ancestor`) offered as measured | class is derived: no executed test ranks `landed`; M2 | none for `measured`; it still counts where `landed` is the floor |
| bind an unrelated always-green test | M2 | a test that reaches the change and asserts nothing about it |
| bind the whole suite | M3, S2 | none |
| a test that never fails | bugs: `passed` on the before tree is refused. Others: the scheduled replay reverts the ticket's hunks and expects a failure | a vacuous test on a non-bug ticket until it is sampled; grimble's defeater checks are the static answer later |
| make the before tree unbuildable to get the fallback | the fallback keeps its outcome and is counted apart; `regression_fallback = "none"` removes it | a test that needs a symbol the fix introduced; honest cases exist |
| edit the fix after proving it | `regression.patch` compared at close and land | none |
| a skipped, ignored or retried test counted as a pass | manifest outcomes: `skip` never binds, `flaky` is shown | a flake that passed on retry |
| measured on a branch, landed differently | M4 | `patch-equal` means the same change on another base; a summary at the landed commit removes it |
| bind the green tests of a red run | S4 | a failing test the graph cannot tie to the diff |
| tests fail, so offer `commit` instead | M5 | the waiver, which is counted and reviewed |
| lower the floor (retype to chore, re-point to 1) | monotone floors from `field` events | a ticket filed small from the start; PM007 and PM026 catch user-visible and public-surface changes |
| the author, or its sub-agent, attests its own work | A1 (names from git and the caller today; IA 2 adds lease principals and session lineage), A2 (frob launches the reviewer) | one OS user can write any ledger event by hand (IA 9). Local checks are tamper-evident, not tamper-proof; the CI comparison, the replay and `ticket doctor` are the detectors |
| rubber-stamp review | A4, sticky rejection, the probes and canaries of IA 5.3 | a wrong but well-cited judgement; IA's sampled human audit |
| waive everything | W1 to W3 | a plausible reason, visible per ticket and in the shares |
| forge a manifest | `ci` is verified against the run; the digest is in every record; step 5 of 5.5 | `local` and `train` manifests are as trustworthy as the process that wrote them |

## 7. Config

```toml
[pm.evidence]
landed_max_points = 2                       # largest task or invariant whose free-form criteria may close on `landed`; 0 lets none
regression_types = ["bug", "incident"]      # ticket types that must name a regression test
regression = "fails-before"                 # tier asked of them: "fails-before", "added" or "off"
regression_fallback = "added"               # when the before tree cannot be measured: "added" or "none"
waiver_review = ["bug", "incident", "security"]   # types whose --no-evidence and --no-regression need an independent verdict
max_tests_per_criterion = 50                # most tests a record may offer for a criterion without one in the ticket's own diff
summary_sources = ["local", "train", "ci"]  # run summaries a record may be bound from
max_landed_share = 0.3                      # PM052: share of the last share_window leased closes
max_waived_share = 0.05                     # PM053: the same, for waivers
share_window = 50
audit_sample = 5                            # closed tickets replayed by one scheduled audit run; 0 turns it off
```

Read from the base ref like the other repository-wide `[pm]` tables (`PmConfig::load_repo_wide`), so
a branch cannot lower its own floor; materialized by `frob init` and `config sync`. Not
configurable: the rank order, the class of a provider, `measured` for numeric criteria, M5.

## 8. Error codes and rules (names)

New, each with an `ErrorDoc` and a `next` command:

| Family | Codes |
|---|---|
| `E-EVIDENCE-COMMIT-` | `NOT-ON-BASE`, `UNNAMED`, `OFF-SCOPE`, `GONE` |
| `E-EVIDENCE-SUMMARY-` | `MISSING`, `STALE`, `TEST`, `RED`, `SOURCE` |
| `E-EVIDENCE-REGRESSION-` | `PASSES-BEFORE`, `NOT-IN-DIFF`, `NO-FIX`, `STALE` |
| `E-EVIDENCE-` | `UNRELATED`, `STALE-HEAD`, `WAIVER-REASON` |
| `E-DONE-` | `CLASS-LOW`, `REGRESSION-MISSING`, `WAIVER-UNREVIEWED` |
| `E-DOCTOR-` | `REGRESSION-UNPROVEN`, `SUMMARY-CONTRADICTED` |
| `E-TESTS-` | `JUNIT`, `SUMMARY-DIRTY`, `SUMMARY-COMMIT` (EC8: `frob test record` and `show`) |

Changed: `E-EVIDENCE-MISSING` leads with the cheapest class the floor admits (for work on the base
that is `--provider commit` or `--from-summary`, not `frob work`); `E-DONE-CRITERIA-UNBOUND` lists
each unbound criterion's floor and one command per admissible class; `E-DONE-CRITERIA-NOT-TESTED` is
folded into `E-DONE-CLASS-LOW` (pre-v1, no alias); `E-LAND-CHECK-RED` carries the test names when a
train member is red on its named tests; `E-DOCTOR-ATTESTATION` accepts `agent:NAME` when NAME is in
`reviewer_agents` at the base.

Rules: `PM052` landed-share and `PM053` waived-share, over leased closes made after the keys exist
at the base. Backfilled closes are counted apart and never fire them.

## 9. CLI and breadcrumbs

| Verb | Addition |
|---|---|
| `frob ticket evidence add` | provider `commit`; `--from-summary [OID]`; `--defer`; `--review` (attestation by the listed reviewer agent). `--help` prints the class each provider yields, generated from `Provider::ALL` |
| `frob test prove` | new: the regression check of 4.3; `--audit` for the scheduled replay |
| `frob test record`, `frob test fetch`, `frob test show` | new: write a manifest from a junit report; fetch CI's for a commit; print the summary at a commit and the tickets bound to it |
| `frob ticket backfill` | new: 5.6 |
| `frob ticket close`, `frob land` | `--no-regression KIND` |
| `frob ticket doctor` | `--evidence`: the shares of 3.5 |

Breadcrumbs, per feature (the contract of [discoverability.md](../shared/discoverability.md) 5):
`--help` on the verb and on its group (`frob test --help` lists run, prove, record, fetch, show);
every refusal carries the exact next command as a structured remedy and `frob explain CODE` prints
the same; `frob next` lists "N open tickets have work on the base" with `frob ticket backfill
--dry-run`, and "N bug tickets lack a regression test" with `frob test prove`; `frob tutorial
evidence` gains three steps (close landed work, prove a bug, bind from a summary) with their
MANIFEST rows; `frob agent brief` states the floors and the bug rule in four lines; `ticket show
--help` carries the class legend; one walk-test row per verb.

## 10. Migration

- **Closed tickets: none change.** Floors and the bug rule run only inside close and land. No rule
  re-judges a terminal ticket, and no event is rewritten. The class shown for an old record comes
  from its provider alone: test runner `measured`, attestation `attested`, `file` and test-less
  `command` `landed`, `evidence-bypass` `waived`.
- **Open tickets** keep their records. At close the static checks apply with no re-run; a record
  that fails M2 or M4 no longer binds its criterion and the refusal names `--from-summary`.
- **The 362 host-landed tickets**: after EC6 the next `frob remote refresh` writes their `commit`
  records and closes those `landed` can close; `ticket backfill --dry-run` lists the rest.
- **Config**: `config sync` materializes `[pm.evidence]`. `done_requires` is unchanged: floors ride
  inside `criteria_evidenced`.
- **Docs to edit when slices land**: tickets.md 3 and 6, pm-and-releases.md 4 and its PM table, the
  IA class table (add `waiver`; the attestation tier follows the floor), throughput.md b3.

## 11. Slice plan

Builder tickets, in order; none is filed yet. Points use the repository's scale.

| # | Title | Pts | Needs |
|---|---|---|---|
| EC1 | Evidence class: derive it from a record, read provider `commit`, print it per criterion in `ticket show`, the brief and `evidence list` | 2 | - |
| EC2 | Provider `commit`: `evidence add --provider commit`, checks L1 and L2, the `[commit]` block, default commits from the `land` event and `named::scan` | 3 | EC1 |
| EC3 | Provider `commit`: scope and substantive lines (L3), survival and revert detection (L4), re-run at close and land | 3 | EC2 |
| EC4 | Reviewer attestation: `evidence add --provider attestation --review` through `gob_review` (A1 to A4), `by = agent:NAME`, doctor accepts it | 3 | EC1 |
| EC5 | Floors: `[pm.evidence] landed_max_points`, the floor table, monotone type and points, M5, `E-DONE-CLASS-LOW`, the reworded `E-EVIDENCE-MISSING` | 3 | EC3, EC4 |
| EC6 | Host land writes the `commit` record and closes what the floors allow | 2 | EC5 |
| EC7 | Tie to the change: M2, M3 and M4 as static checks at add, close and land | 3 | EC5 |
| EC8 | Run summary: the manifest, `frob test record` and `frob test show`; `frob test run` writes one | 3 | - |
| EC9 | `evidence add --from-summary`: S1 to S5 and the `[summary]` block | 3 | EC7, EC8 |
| EC10 | `frob ticket backfill` and the `frob next` backlog line | 3 | EC6, EC9 |
| EC11 | Bug rule, static half: the `[regression]` block, tier `added`, `E-DONE-REGRESSION-MISSING`, `--no-regression KIND`; ships with `regression = "added"` | 3 | EC7 |
| EC12 | `frob test prove`: the before tree, the prove checkout, outcomes, fallback, `--repeat`; `fails-before` becomes the default | 5 | EC11 |
| EC13 | Reviewed waiver: `waiver_review`, subject class `waiver`, W1 and W2 | 3 | EC4, EC11 |
| EC14 | Train: `--defer`, one run per candidate, resolve members, red by test name, the `regression.patch` check | 5 | EC9, EC12 |
| EC15 | CI: upload the manifest on every run (never failing the job), `frob test fetch`, the comparison in `remote refresh` | 3 | EC9 |
| EC16 | `ticket doctor --evidence`, PM052, PM053, shared-commit and cited-test lists | 3 | EC5 |
| EC17 | Scheduled audit: `frob test prove --audit`, the workflow, `E-DOCTOR-REGRESSION-UNPROVEN` | 3 | EC12 |
| EC18 | Tutorial steps, agent brief, walk-test rows, edits to the sibling design pages | 2 | EC14 |


EC11 status: built. `--regression-test ID` on `ticket evidence add` writes the `[regression]` block at tier `added` after checking the id is an executed test of a passing measured record and the ticket's diff adds it or sits in a hunk whose header defines it (`E-EVIDENCE-REGRESSION-NOT-IN-DIFF`); close and land re-run that check (`E-DONE-REGRESSION-MISSING`). `--no-regression KIND --reason TEXT` waives it without the independent review of EC13 and records an `evidence-bypass` event with `scope` and `kind`. `--no-evidence` does not excuse it.

EC12 status: built. `frob test prove T --test ID [--accepts N] [--repeat N]` (`frob_evidence::commit::prove`) reverses the ticket's non-test hunks (zero-context patches, newest commit first; a test hunk is in a test file, a `#[test]` fn, a `#[cfg(test)]` module or a `def test_` function) in a throwaway worktree `<common>/frob/prove-checkout` (own target dir `prove-target`; removed on every exit), runs the test at the tip `--repeat` times and on the before tree until its first failure, and appends one record whose `[regression]` block carries `patch` and `before = {outcome, tree, digest, runs, failed}`. `failed` writes tier `fails-before`; `passed` is `E-EVIDENCE-REGRESSION-PASSES-BEFORE`; `build-failed`, `revert-conflict` and `test-missing` fall back to tier `added` (kept outcome) when `regression_fallback = "added"`, else `E-EVIDENCE-REGRESSION-UNMEASURED`; no non-test hunk is `E-EVIDENCE-REGRESSION-NO-FIX`. Added beyond the table: `E-EVIDENCE-REGRESSION-TIP` (the test did not pass at the tip) and `E-EVIDENCE-REGRESSION-CHECKOUT` (worktree or provider failure). `[pm.evidence] regression` now defaults to `fails-before`. `E-EVIDENCE-REGRESSION-STALE` is EC14; `--audit` is EC17.

EC13 status: built. `[pm.evidence] waiver_review` (default bug, incident, security; read from the base ref) lists the types whose waivers need an independent verdict. `frob ticket evidence waive T --scope regression|evidence [--kind KIND] --reason TEXT --review [--reviewer NAME] [--verdict FILE]` (`frob_evidence::waiver`) runs the one review path of `gob_review::review_packets` on a packet of class `waiver` (tier review; extra questions `waiver.kind_right` and `waiver.instead_cited` beside the common `q1_addressed` and `q2_cheaper_fix`) and records an `evidence-bypass` event with scope `regression-review` or `evidence-review`, the reviewer `agent:NAME`, the digest of the claim and the verdict document. W1 (`E-EVIDENCE-WAIVER-REASON`) is the review-reason check, applied at the verb and at the close of a type in `waiver_review`; W2 (`E-DONE-WAIVER-UNREVIEWED`) is `DoneGuard`'s refusal when `--no-regression` or `--no-evidence` is used without a verdict that stands (reviewer still listed at the base ref, digest of ticket, scope, kind and reason matches), so `ticket close`, `land` and the train all enforce it. Not built: the `human` tier for security (the sessions that could meet it are not distinguished yet, so security takes tier review like the others) and W1 on types outside `waiver_review`, which keep today's free-text reasons.

EC17 status: built. `frob test prove --audit` (`frob_evidence::commit::audit`) takes the newest closed ticket's `fails-before` record for each of the newest `[pm.evidence] audit_sample` tickets (key added, default 5, 0 off, read from the base ref), reverses its non-test hunks at the checked-out tip in a throwaway worktree `<common>/frob/audit-checkout` and runs the named test there up to 3 times. `failed` is `confirmed`; `passed` is `unproven`; a before tree that cannot be measured, or a ticket whose work is not in the checkout, is `inconclusive` and writes nothing. A decisive replay is written as a ticket note starting `frob-audit-replay:` (no evidence record), and `ticket doctor` reports `E-DOCTOR-REGRESSION-UNPROVEN` for each test whose newest replay note is `unproven`, so a later confirming replay clears it. `.github/workflows/regression-audit.yml` runs it weekly and on demand, never required. Not built: the replay of non-bug measured records (the same question for the tests of non-bug tickets) and the audit lines of `ticket doctor --evidence`; the note reaches the shared ledger only as far as the runner's ledger sync pushes it.

55 points. EC1 to EC6 close the small landed tickets; EC7 to EC10 close the rest of the backlog from
one run; EC11 to EC13 are the bug rule; EC14 and EC15 make the train and CI the measurers.

## 12. Decisions taken (the owner may reverse any)

| # | Decision | For | Against |
|---|---|---|---|
| 1 | `attested` ranks above `landed` (the draft had it below) | a second party judged the criterion, and A3 makes it include the landed checks | a model's judgement can be wrong where a mechanical check cannot |
| 2 | The name `landed` is kept although the rank also holds `file` and test-less `command` records (alternative: `present`) | the owner's word; one fewer rename | a `file` record tagged `landed` reads oddly |
| 3 | The class is derived from the record, never declared | nothing to lie about | every new provider must be classified in code |
| 4 | `landed` never meets a Given/When/Then or numeric criterion | a commit shows presence, not behaviour; the built rule for `command` and `file` | most story criteria cannot burn down on `landed`; they go through a summary |
| 5 | Points lower the floor only for task and invariant, at 2 or under, monotone | small mechanical work is much of the backlog | points are the author's own number |
| 6 | Host land writes the `commit` record itself, for every criterion `landed` may meet | 362 failed closes [M] need no agent | nobody said which criterion the commit meets; the floor table bounds where that matters |
| 7 | Fail-before runs on demand locally, with a sampled scheduled replay; not in the train, not in required CI | minutes instead of an hour; no required step that reds on ledger state | local assurance is `process`; a forged record lives until it is sampled |
| 8 | The before tree is the tip with the non-test hunks reverted, not a checkout of the parent | warm build; survives squash and cherry-pick; works for work landed long ago | not literally the parent; later edits to the same lines give `revert-conflict` and the fallback |
| 9 | A before tree that cannot be measured falls back to tier `added` by default | a fix that adds API cannot fail any other way | a cheap dodge; counted apart, and `"none"` closes it |
| 10 | `regression = "fails-before"` by default for bug and incident; security is not in `regression_types` | tickets.md already promises it for bugs | stricter the day it lands; a security fix often has no public failing test (its floor is still `measured`) |
| 11 | "Summary testing" is a named selection from a per-commit manifest (5.1) | removes the run, keeps the per-ticket claim | the author must still name tests per criterion |
| 12 | The train closes on its own run; CI confirms afterwards | CI takes 40 to 60 minutes, was 73% red [M], and a failed earlier step (clippy, rustdoc) skips nextest on that leg | `train` trust is below `ci`; a contradiction is found after the close |
| 13 | The manifest is a blob in the artifact store with its header in each record; no new ledger object | no ledger growth, no new fold | an expired blob cannot be re-verified and reads Unmeasured |
| 14 | Floors ride inside `criteria_evidenced`; no new `done_requires` name | no config migration; on wherever criteria are enforced | floors cannot be switched off apart from that requirement |
| 15 | Backfilled closes are counted apart from PM052 and PM053 | the burn-down does not red the share rules | a place for `landed` closes to sit unseen by the cap; the doctor prints the count |
