# How work lands: the design

> **Status:** draft | **Owner:** frob | **Decisions:** FL1 to FL13; the owner agreed to FL7 and FL12, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

13 decisions. Each has the question, the best case for and against, what was decided, a snippet that shows the hard part, and the exact rules.
Two agents argued opposite sides on the six hardest questions; readers who had never seen the project tested the words. The numbers are explained in
[03-evidence.md](03-evidence.md). **[E]** marks an estimate, everything else was measured on 24 December 2026.

Rules that a later decision changed (FL14 to FL29, in [the open points of the same month](../open-points-2026-12/00-START-HERE.md)) are written here as they are now, with a link.

No snippet has been run. They show the shape, not finished files. Ticket ids, commits and times in them are made up.
Marks such as EC12, S4 or "decision 12" are explained in [evidence-classes.md](../../frob/evidence-classes.md).

| | Decision | In short |
|---|---|---|
| [FL1](#fl1) | Which check runs when | cheap and often red: before landing. Expensive and rarely red: after landing, for a whole batch |
| [FL2](#fl2) | Where things are built | on GitHub's machines, not on the PC |
| [FL3](#fl3) | The self-check in under a minute | a checker built once, with its cache, by the last green run |
| [FL4](#fl4) | How tickets land | in batches; the commit that lands is the commit that was checked |
| [FL5](#fl5) | The full test run | one at a time, never cancelled, every step reports |
| [FL6](#fl6) | CI as an acknowledgement | one green run confirms every ticket up to its commit |
| [FL7](#fl7) | When the full run is red | landing goes on, with an owner, a deadline and a limit |
| [FL8](#fl8) | New errors | stop the ticket that brings them, and no other |
| [FL9](#fl9) | What could blind the tests | is fully tested before it lands |
| [FL10](#fl10) | Proof that a bug is fixed | built once per batch on GitHub |
| [FL11](#fl11) | Work done again and again | nine kinds, each now done once |
| [FL12](#fl12) | The rule COH001 and tests | it stops judging test functions |
| [FL13](#fl13) | The slow lane | fuzz, command timing, binaries: a few times a day |

**Words**

| Word | Means |
|---|---|
| quick checks | everything that must be green before a ticket lands: no behaviour tests, about 10 minutes **[E]** |
| landed | on `dev-next`. Quick checks are green, tests are pending, others may build on it |
| full test run | all tests on Linux and Windows, on the newest landed commit |
| tested | a full test run was green on a commit that holds the ticket. That commit carries the mark "all tests"; the branch `experimental` follows it |
| untested limit | how many landed tickets may wait for a full test run |
| structural test | a test that reads this repository and compares it with a list (does every rule have a page, is this call allowed here) |
| pinned checker | the self-check program and its cache, saved by the last green full test run |
| slow lane | checks that nobody waits for: a few times a day |

**The whole way**

```
 builder                 quick checks, ~10 min            coordinator                  full test run, ~30 min

 commits, pushes ----->  try/K7Q2HM4
                         red: fix, two rounds at most
                         green ------------------------>  batch/1224-1830
                                                          quick checks once more, on the batch
                                                          green: dev-next moves  ----->  one runs, the newest waits
                                                          = LANDED                       green = TESTED,
                                                          others build on it               tickets close
                                                                                         red: find the ticket,
                                                                                           repair or revert it
```

---

<a id="fl1"></a>

## FL1. Which check runs when

**Question.** Can work be accepted without running all the tests?

**For.** Since 19 December only 4 of 447 landed tickets broke a behaviour test: about 1 in 100. All tests take 15 minutes on Linux and 14 to 23 on each of three Windows machines.
Running them for each ticket would mostly prove what is already true.

**Against.** 1 in 100 is a lower bound, because old errors hid the tests in 21 of 66 red runs. A broken base wastes the time of everybody who builds on it.
No study compares "test before the merge" with "repair after it".

**Decided: yes.** A check runs **before** landing when it is cheap and often red. It runs **after** landing, for a batch, when it is expensive and rarely red.
It runs a few times a day when nobody builds on its answer.

| Check | How often red since 19 December | Time on GitHub | From now on |
|---|---|---|---|
| self-check (`frob check` with all rules) | 59 of 64 runs | 19 min; 34 to 51 s with a pinned checker | before landing |
| clippy, for Linux and for Windows | 16 of 66 | 86 s each | before landing |
| rustfmt; spelling | 12 of 66; 7 of 66 | under a minute | before landing |
| rustdoc | 8 of 53 | 87 s | before landing |
| outside tools: zizmor, actionlint, cargo-deny, cargo-shear | 0 of the 18 runs that reached them | seconds | before landing |
| structural tests | in at least 19 of the 29 runs with a failing test (since 16 December) | not known alone: **measure first** | before landing |
| generated files up to date | 3 of 21 | 72 s | the run writes them itself (FL4, FL11) |
| all other tests, on Linux and Windows | 4 real breaks in 447 tickets | 15 min; 3 x 14 to 23 min | after landing |
| command timing (`profile`) | 11 of 66 | 26 min | slow lane |
| fuzz; cone comparison (does a check of one ticket find what the full check finds?) | never | 8 min; a few minutes | slow lane |
| binaries for the dev channel, macOS | - | done 80 min after the start | slow lane |

```
a full run that covers five tickets                                             green runs to expect
  today: every 4th ticket brings a static error                                 about 21 of 100
  from now on: static errors stop before landing, 1 ticket in 100 breaks
  a test, 2 runs in 100 fail because of a flaky test                            about 93 of 100   [E]
  the same, if breaks are three times as frequent as we can see today           about 84 of 100   [E]
  not counted: broken machines and downloads
```

**Rules**

1. Each check has exactly one place: before landing, after landing, slow lane. The table above is the list. A new CI step without a place fails the parity test (47XN44N).
2. A check moves when its numbers move: red in more than 1 of 10 batches and under 3 minutes: before landing. Never red in 200 runs: slow lane.
3. Static errors are never "acknowledged later". One in four tickets brings one, so a batch would nearly never be clean, and everything built on it inherits the error.

<a id="fl2"></a>

## FL2. GitHub's machines build, the PC does not

**Question.** Where do builders compile and test?

**For GitHub.** The PC has memory for one heavy build at a time. A ticket costs about 9 minutes of it:
3.5 for a cold build, 5 to 6 for the tests of one crate (audit of 18 December). At 45 tickets a day
that is about 7 hours of standing in line **[E]**. GitHub gives a public repository machines with 4 cores and 16 GB for nothing, 20 at once on a free account.

**For the PC.** `cargo check` answers in seconds and catches most mistakes of the builder's own making. A round trip to GitHub takes 10 minutes. GitHub can be down.

**Decided: the PC keeps what takes seconds and little memory; everything else goes to GitHub.** Teams with many agents do the same in their own way. The Bun port told its
agents not to run cargo, ran `cargo check` once per crate for all of them and wrote the errors into files. Huntley allows many helpers, but only one for Rust builds.

```bash
# a builder, from the first line to the last. K7Q2HM4 is the ticket. Plain git works today; later `frob work K7Q2HM4`
# takes the place of the first line, `frob sync` of the next two git lines (FL16), and `frob land K7Q2HM4 --wait 9m` of the last two (FL30)
git switch -c K7Q2HM4 origin/dev-next
#   ... edit; cargo check -p frob-lease; cargo nextest run -p frob-lease -E 'test(release_after_crash)' ...
git fetch -q && git rebase origin/dev-next
git push --force origin HEAD:refs/heads/try/K7Q2HM4               # your own branch. Force, because the run adds a commit to it. A commit that the rebase makes empty is dropped
url=$(gh workflow run quick.yml --ref dev-next -f branch=try/K7Q2HM4)
gh run watch "${url##*/}" --exit-status --compact                 # one blocking wait, at most 10 minutes; once more if needed

#   red. The last job prints one line per new error and nothing else:
#     crates/frob-lease/src/claim.rs:88:1  COV001  `release_all` is public and no test names it
#     docs/reference/leases.md:12:3        DOC002  link to claim.md#release has no target
#   fix both, commit, push, start again. Red a second time after that: hand it to the coordinator, with the list.
```

**Rules**

1. On the PC a builder may run `cargo check -p <its crate>` and single tests it wrote, in a warm build folder (`[worktree] target_slots = 3`: built, but switched off).
   One cargo at a time on the whole machine.
2. Never on the PC: a whole suite, clippy, rustdoc, `cargo dev gen`, a self-check built from source, a double build to prove a bug.
3. A builder pushes to `try/<HANDLE>` and nowhere else. Only there may anybody push with force.
4. At most two red rounds. Then the coordinator decides: a smaller ticket, another builder, or a person. (Stripe has the same limit for its agents.)
5. A ticket that needs another one starts from that ticket's `try/` branch as soon as it is green. It does not wait for the landing.
6. Memory no longer limits the number of builders. Start with 6. Add one while quick checks wait less than 2 minutes for a machine.
7. Trial: 20 tickets with no compiling on the PC at all, 20 with rule 1. Keep the way that needs fewer red rounds per ticket.

**Room to grow [E].** The full run uses 7 of the 20 machines and a quick check at most 3. So 4 quick checks run at once, about 24 an hour, batches included;
while the slow lane runs it is 2 at once, 12 an hour.
The busiest hour so far landed 20 tickets, the median hour 3. When quick checks wait for machines, the slow lane runs less often.

<a id="fl3"></a>

## FL3. The self-check in under a minute

**Question.** The self-check is the check that is red most often, and it costs 13 to 24 minutes. How can it run for each ticket?

**For a saved checker.** Today every run builds the checker without optimisation, builds the same crates up to three times, and then reads all files again from an empty
cache. An optimised one with a filled cache needs
34, 43 and 51 seconds on the same machines and 2.7 GB of memory. 90% of new errors came from rules that did not change in that push, so a slightly older checker would have found them.

**Against.** It misses an error of a rule that the ticket itself changes. A checker or a cache that somebody could replace would hide errors.

**Decided: the last green full run saves the checker and its cache; the quick checks take them from that run.** They come from the run itself, not from GitHub's cache
store, and so no secret is needed (rules 2 and 3).

```yaml
# .github/workflows/quick.yml, shortened. Pin every action by its commit, as ci.yml does.
name: quick checks
run-name: quick ${{ inputs.branch }}
on: { workflow_dispatch: { inputs: { branch: { required: true, description: "try/<HANDLE> or batch/<name>" }, tests: { description: "extra tests, for a repair" } } } }
concurrency: { group: "quick-${{ inputs.branch }}", cancel-in-progress: true }   # a newer push of the same ticket replaces the older run
permissions: { contents: read }
env: { SCCACHE_GHA_ENABLED: "true", SCCACHE_GHA_RW_MODE: READ_ONLY }              # only the full run fills the build cache

jobs:
  generate:                              # runs code of the ticket: no right to write
    outputs: { sha: "${{ steps.gen.outputs.sha }}", tree: "${{ steps.gen.outputs.tree }}" }
    steps:                               # check out inputs.branch, install the toolchain, then:
      - id: gen
        run: |
          echo "sha=$(git rev-parse HEAD)" >> "$GITHUB_OUTPUT"   # every later job checks out this commit, not the branch: it may move
          cargo dev gen all
          git add -A && git diff --cached --binary > generated.patch
          echo "tree=$(git write-tree)" >> "$GITHUB_OUTPUT"      # lint and structure apply the patch and compare their tree with this one
      - uses: actions/upload-artifact    # generated.patch

  text:                                  # runs NO code of the ticket, so it may push
    needs: generate
    permissions: { contents: write, actions: read }
    steps:                               # gate/ is a checkout of dev-next, tree/ of the ticket. Scripts always come from gate/
      - run: |                           # program, filled cache and the key that signed it, all from the last green full run on dev-next.
          # Only such a run has the artifact (FL5). GitHub's own "success" is not asked: a test that only ran out of time ends a job red (FL7, rule 2)
          for run in $(gh run list --workflow ci.yml --branch dev-next --event push --limit 30 --json databaseId --jq '.[].databaseId'); do
            gh run download "$run" -n pinned -D ~/pinned && break; done
          tar -C ~/pinned -xpf ~/pinned/pinned.tar                      # a tar: an artifact loses file rights
          echo "XDG_CONFIG_HOME=$HOME/pinned/config" >> "$GITHUB_ENV" && echo "XDG_CACHE_HOME=$HOME/pinned/cache" >> "$GITHUB_ENV"
      - run: |
          python3 gate/.github/scripts/only-generated.py generated.patch   # refuses a patch that touches anything else
          cd tree && git apply --index ../generated.patch && git commit -m "chore: generated files" && git push origin "HEAD:$BRANCH"
          uvx typos
          python3 ../gate/.github/scripts/new-errors.py ~/pinned/frob "$(git merge-base HEAD origin/dev-next)" HEAD   # FL8

  lint:      { needs: generate }         # rustfmt, clippy, clippy for Windows, rustdoc on the touched crates and what depends on them; outside tools
  structure: { needs: generate }         # the structural tests, the tests of the crates the ticket changes, and inputs.tests
  verdict:                               # lowers the baseline in a commit of its own (FL22), prints the new errors, uploads result-<attempt>.json, and sets the mark "quick checks" with that address on the
    needs: [text, lint, structure]       # newest commit of the branch (FL30). Reads only the part files of the other jobs
    if: ${{ !cancelled() }}
    permissions: { statuses: write, contents: write, actions: read }
```

**Rules**

1. The run is started with `--ref dev-next`. It then uses the check definition of `dev-next`, so a ticket cannot loosen its own check.
   A run started on another branch does not count; `gh run view` shows it. GitHub asks that the file also exists on `main`.
2. The checker is an artifact of the last green full run, not an entry in GitHub's cache. A run can write only its own artifacts, so where it comes from is the proof.
   An entry in the cache could be written by code of a ticket.
   For the same reason the job that builds the checker does not use the shared build cache.
3. The checker ignores a cache that is not signed with the machine's own key. The job that saves the checker saves that key with it.
   The key is worth nothing outside this one artifact, so it need not be secret. `security.md` 2.2 names only the way with a secret; it gets this one too.
4. A ticket that changes a rule of the program is checked by both, the pinned checker and the one built from its own tree, and what only one of them finds counts too
   ([FL19](../open-points-2026-12/04-frob.md#fl19)). That is about 5% of commits and takes them about 5 minutes longer **[E]**.
   A program that is not pinned yet cannot be asked for a new option, so a workflow that needs one lands in two steps ([FL30](../open-points-2026-12/04-frob.md#fl30)).
   Any other change in how the checker behaves shows when the next pinned checker is built (FL5, rule 3).
5. There is no saved checker yet, or it is gone after 90 days: the job builds it. That costs 10 to 15 minutes **[E]**, once.
6. The PC can use the same trick: the dev channel already publishes the Windows programs. One at a time, from 4 GB of free memory on. The owner agreed (question 3 on the first page).

<a id="fl4"></a>

## FL4. Landing in batches

**Question.** Two tickets can each be clean and still not fit together. Who notices, and when?

**For one more check.** Without it, `dev-next` holds a commit that nobody checked. Shared files such as `docs/README.md` can be written once for the batch instead of once per ticket.

**Against.** 10 more minutes per batch. Landing is quick today: half of all finished commits land at once, the others after 5 minutes (median).

**Decided: the commit that lands is the commit that was checked.** The extra minutes hold nobody up: builders do not wait for the landing.

```bash
# the coordinator. Four tries are green and wait: K7Q2HM4 M3D8WXA T5R9ENC B6V1JKZ. dev-next has moved since they were checked.
git fetch -q && git switch -c batch/3fa91c2b.1 origin/dev-next      # batch/<first 8 of the tip>.<round>
git cherry-pick <their commits, without the "chore: generated files" ones>
git push origin HEAD:refs/heads/batch/3fa91c2b.1                    # refused if somebody else has built it: then go on with theirs
gh workflow run quick.yml --ref dev-next -f branch=batch/3fa91c2b.1
#   text       green
#   structure  green
#   lint       RED   crates/frob-worktree/src/cleanup.rs:88  cannot find function `release_all` in module `claim`
#
# Each of the four was green alone. M3D8WXA renamed release_all; T5R9ENC still calls it by the old name.
# The error is in a file that T5R9ENC changed, so that ticket goes back to its builder. The other three start again as batch/3fa91c2b.2: green at 9c41d07.

git push origin 9c41d07:refs/heads/dev-next      # no --force: refused if somebody else landed meanwhile. Then build the batch again
#   landed, tests pending: K7Q2HM4 M3D8WXA B6V1JKZ
```

**Rules**

1. `dev-next` has not moved since the try: the checked commit lands as it is. No second run.
2. Otherwise all green tries that wait go into one batch, at most 8 (`[land] batch_max`, today `train_max`).
3. An error names a file. The ticket that changed that file leaves the batch and joins none before it has a new commit; the rest starts again.
   A try that does not apply on the others leaves too, with the name of the file and of the other ticket. No ticket changed the file of an error, or two did: each ticket gets its own quick checks on the new `dev-next`, four at a time. All green alone:
   the first one lands, the others are checked again on top of it.
   A red run that names no file is started once more; red again, nobody leaves and somebody has to look.
4. `dev-next` only ever moves forward, to a commit whose status "quick checks" is green, and never with force.
5. An error that `dev-next` has by itself belongs to no ticket: it gets a repair of its own, which goes first. While a repair or a batch is being checked, nothing else lands.
6. The yes for an exception, and for a change to how we check, comes before the batch. The yes on a criterion may come after the landing ([FL15](../open-points-2026-12/04-frob.md#fl15)).
7. These steps are a few lines in the landing procedure at first. `frob land` does them later (TTT7E5Z):
   it remembers nothing, and each call takes the next step ([FL30](../open-points-2026-12/04-frob.md#fl30)).
   It takes the place of `train run`, `train drain` and `--train`, picks with `git cherry-pick -x` and pushes with `--atomic`
   ([FL15](../open-points-2026-12/04-frob.md#fl15)). A ticket that must not land gets a no, `frob reject ticket:K`.

<a id="fl5"></a>

## FL5. The full test run

**Question.** How does a run on every landing not turn into a queue of old runs, or a row of cancelled ones?

**For "the newest waits".** A commit holds everything before it, so testing the newest one tests them all. Runs that wait for older commits are pure loss.

**Against.** A red run then covers several tickets, and somebody has to find the right one (FL7).

**Decided: one run at a time, the newest commit waits, a running one is never cancelled.** GitHub does exactly this when `cancel-in-progress` is off:
one runs, one waits, a newer one takes the waiting place.

```yaml
# .github/workflows/ci.yml, the lines that change
on: { push: { branches: [dev-next, main] }, workflow_dispatch: {} }   # by hand: only for FL9
concurrency: { group: "full-${{ github.ref }}", cancel-in-progress: false }

jobs:
  tests:                                                # Linux, and Windows in three parts
    strategy: { fail-fast: false }
    steps:
      - run: cargo dev ci --step nextest
      - if: ${{ !cancelled() }}                         # a red step no longer hides the next one
        run: cargo dev ci --step gen
      - if: ${{ !cancelled() }}
        run: ~/pinned/frob test record --junit target/nextest/ci/junit.xml   # exists; one line per test: `pass<TAB>frob-land::it sweep::...`
      - if: ${{ always() }}
        run: echo '${{ toJSON(steps) }}' > part-linux.json      # how each step ended. The last job reads these files (FL30)
      - if: ${{ always() }}
        uses: actions/upload-artifact                   # the list of results and the part file, green or red
  result:                                               # after a red run too. Starts nothing of this commit
    needs: tests
    if: ${{ !cancelled() }}
    permissions: { statuses: write, actions: read }
    
    outputs: { state: "${{ steps.end.outputs.state }}" }
    steps:                                              # frob is the pinned one, as in FL3
      - id: end                                         # joins the lists of all jobs. Tests are judged by them, other steps by how they ended (FL30)
        run: ~/pinned/frob test record --result "result-$GITHUB_RUN_ATTEMPT.json" --state-to "$GITHUB_OUTPUT"
      - id: up
        uses: actions/upload-artifact                   # result-1.json, kept 90 days
      - run: gh api "repos/$GITHUB_REPOSITORY/statuses/$GITHUB_SHA" -f context="all tests" -f state="${{ steps.end.outputs.state }}" -f target_url="${{ steps.up.outputs.artifact-url }}"
  pinned:                                               # builds the optimised checker from this commit, runs it once, saves program, cache and key
    needs: result                                       # so it saves only what a green run has seen, and never from a branch that has not landed
    if: ${{ !cancelled() && needs.result.outputs.state == 'success' && github.ref == 'refs/heads/dev-next' }}
```

**Rules**

1. It runs tests, and what only the current source can tell: the test selection, the rule scaffold, rustdoc and generated files on Windows.
   The ledger's doctor is no part of it, because its faults belong to no commit ([FL17](../open-points-2026-12/04-frob.md#fl17)). It does not repeat the quick checks:
   they were green on this very commit.
2. All tests green on both systems: the commit gets the mark "all tests". The next `frob land` of anybody moves `experimental` (`[land] tested_branch`) to the newest commit
   that has it. The run cannot do that itself:
   GitHub refuses a run any push that carries a changed workflow file. What a run says stands in the file its last job uploads, green or red;
   the mark carries its address ([FL30](../open-points-2026-12/04-frob.md#fl30)).
3. The new pinned checker also checks the tree it was built from. What it finds beyond the old one comes from a change of the checker: one repair ticket (FL8), not a red run.
4. `experimental` means tested, not releasable. `main` moves only to a tested commit with no self-check error and a green slow lane. The run on `main` skips a commit that is tested already.
5. Tickets that change only documentation start no full run and do not count toward the limit. Their commit keeps the mark of the one below it.
6. These rules hold from the first green full run on `dev-next`. Until then the coordinator also pushes to `experimental`, as today, so that the present CI runs, and there is no limit (FL7).

<a id="fl6"></a>

## FL6. CI as an acknowledgement

**Question.** Should CI be treated as a batched acknowledgement?

**For.** It is how TCP does it. The receiver does not confirm every packet. It says "I have everything up to number 8", and only so many packets may be on their way without
an answer. Here one green run says
"everything up to commit 8d20c11 works", and the untested limit (FL7) is the window. The evidence design already has the pieces:
one list of results per commit, and tickets that name their tests in it.

**Against.** `evidence-classes.md` chose otherwise (decision 12): the batch runs its tests locally and CI only confirms, because CI took 40 to 60 minutes, was red 73% of
the time, and a red clippy step hid the tests.

**Decided: yes, for behaviour tests.** The three reasons go away with FL1, FL3 and FL5. A local run would bring the heavy build back to the PC.

```
One batch landed at 18:53 as 9c41d07: K7Q2HM4, M3D8WXA and B6V1JKZ, three bugs.
The full run on 9c41d07 ended at 19:24, RED: one test failed, on Windows only: frob-lease::it expiry::clock_moves_back

  B6V1JKZ  changed grimble-bind. The failing test cannot reach that
           criterion 1  grimble-bind::it caps::nested_call          passed on Linux and Windows
           closed 19:24, by a red run

  K7Q2HM4  changed frob-lease/src/claim.rs. The failing test runs through it
           criterion 1  frob-lease::it claim::release_after_crash   passed on Linux and Windows, but this run does not count for it
           closed 20:26, by the green run on 5e7a0d3: four landings later, and it still holds 9c41d07

  M3D8WXA  the likely cause (FL7). Repaired in 5e7a0d3 and closed by the same run

Nobody started a test for any of the three.
```

**Rules**

1. A green run on commit X makes every ticket landed up to X tested.
2. A red run on X still closes the tickets that no failing test reaches. They count as untested until a green run.
   A link the tool cannot follow counts as reaching (check S4 of the evidence design). Today it can follow none, because nobody hands it the test graph: FN16.
3. When a landed ticket closes depends on the evidence it needs. The share is what 724 tickets since 10 December would have needed:

   | It needs | Share | It closes |
   |---|---|---|
   | landed: documentation, chores, small tasks | 23% | at once |
   | attested: an independent reviewer says yes | 44% | when the reviewer says yes. Reviewers read; they build nothing |
   | measured: a test ran and passed | 33%, mostly bugs | by the next full run that covers it |

   Which tests show a ticket is read from git: those that came with it ([FL29](../open-points-2026-12/04-frob.md#fl29)).

4. Both systems must have a complete list of results, otherwise the run closes nothing. A test that was skipped or did not run proves nothing. A flaky pass counts and is shown.
5. Nobody runs a test in order to close a ticket. A local run is shown as "bound, passed here" and closes nothing ([FL28](../open-points-2026-12/04-frob.md#fl28)).
6. A revert opens its ticket again.
7. In `evidence-classes.md`: decision 12 and step 3 of section 5.5 change to this. Its rule "no new gate on the required CI path" stays: nothing here can turn a run red.

<a id="fl7"></a>

## FL7. When the full run is red

**Question.** Does everybody stop when `dev-next` is red?

**For stopping.** It is the owner's rule of 9 October ("stop the line when it is red"). Nobody builds on a broken base.
OpenClaw goes on while red, and its rules name no owner and no deadline: 46 of 2,159 scheduled full runs were green.

**For going on.** `experimental` has had no green run since 19 December; the rule would have stopped everything for a week.
Google calls blocking everybody whenever something is red "probably misguided" and names one person who
repairs or rolls back. GitHub gives the author 72 hours. In our case 13 of 66 red runs were only about timing.

**Decided: landing goes on, but red has an owner, a deadline and a limit.** Ordinary tickets wait only when a repair did not help, or when too many are untested.
The owner agreed on 25 December 2026. This replaces the rule of 9 October.

```
$ frob status --view landing
landed, tests pending   7 tickets, the oldest for 43 min     you may build on them
tested up to            3fa91c2, 2 h ago                     (branch experimental)
untested limit          7 of 24                              at 24 only repairs and reverts land
full test run           running on 8d20c11 for 12 min, holds 5 of the 7
last finished run       RED on 9c41d07: frob-lease::it expiry::clock_moves_back   (Windows only)
  likely cause          M3D8WXA: the test fails at its commit alone and passes at the one before
  repair due            19:54:  frob work M3D8WXA. Not under check by then: the next `frob land`, whoever types it, lands the revert
  flaky, not counted    gob-serve::it watch::reload   passed on the second try, ticket P4H0SGY
```

**Rules**

1. A failing test runs once more in the same run (`retries = 1`). It passes: the run counts as green, the test is listed as flaky and gets a ticket with an owner.
2. Command timing and time limits never stop and never revert anything. A test that runs into its time limit twice counts as "did not run":
   the run is not red for it, its own ticket stays open, and it gets a ticket.
   One exception: a test that needed less than half of its limit on the last tested commit and now runs into it twice hangs, and that is a failure like any other.
3. Any other failure: the run looks for the cause itself. The failing test runs alone at each untested ticket it can reach, side by side, at most 12 small jobs, one round.
   The first commit where it fails is the likely cause.
4. A repair has to be under check within 30 minutes after the end of the red run; anybody may write it. If none is, the next `frob land` of anybody takes the ticket back.
   Either one is a batch of its own, and its
   quick checks also run the test that failed (`-f tests=`), on the tip and on the try. No cause found: nothing is taken back, and a repair ticket is opened.
   What counts as a repair: [FL30](../open-points-2026-12/04-frob.md#fl30).
5. The repair did not help (the first full run that holds it is red for the same test), or the revert does not apply or is red itself (`revert-failed`): only repairs and reverts land until a run is green.
   `frob land` then says `E-LAND-WAITS` and which of these it is.
6. At most 24 landed tickets that change code may be untested, counted since the last green full run, closed or not: `[land] untested_max = 24`.
   At the limit only repairs and reverts land. Builders keep building.
7. Look again after two weeks. More than 1 in 10 finished runs is red because of a behaviour test: the tests of the touched crates and of what depends on them move before landing.
8. Treated like a red run: the same part of the tests is missing in two finished runs in a row ([FL28](../open-points-2026-12/04-frob.md#fl28)).
   Treated like a failing test: a no of a listed reviewer that comes after the landing ([FL15](../open-points-2026-12/04-frob.md#fl15)).

**Why 24.** 687 real landings since 12 December, replayed. Assumed: 1 ticket in 100 breaks a test, 2 runs in 100 fail for no reason, a repair takes 40 minutes.
Share of landings that would have had to wait:

| Limit | Today's pace, 30 min run | Today's pace, 45 min run | Twice the pace, 30 min run | Twice the pace, 45 min run |
|---|---|---|---|---|
| 8 | 7% | 19% | 38% | 78% |
| 16 | 0.9% | 2.4% | 3.6% | 13% |
| **24** | **0%** | **0.7%** | **0.3%** | **3.8%** |
| 32 | 0% | 0.2% | 0.5% | 1.5% |

A shorter run helps more than a higher limit. While a break is not yet known, 2 to 3 more tickets land on top of it (median), 6 to 8 in the worst tenth.

<a id="fl8"></a>

## FL8. A new error stops its own ticket and no other

**Question.** Which static errors hold up a landing?

**For strict.** Every fourth ticket brings a new static error. Let in once, it is red for everybody, and repairing it later costs a commit of its own:
157 of 1,366 commits since 10 December only repaired style, lint or CI findings.

**For loose.** There are only two results, Error and Unresolved. Some errors are about style. An old error in the same file is not the ticket's fault.

**Decided: strict for what is new, silent about what was there.**

```python
# .github/scripts/new-errors.py: the comparison exists already, as new_findings() in cone-compare.py
base = findings(pinned, tree_of(merge_base))            # the same checker on both trees, so a rule change cannot look like an error of the ticket
now  = findings(pinned, tree_of(head))
old  = {b["fingerprint"] for b in base}                 # a finding is an Error or Unresolved, and both stop. What a rule could not judge is a number, no finding (D65)
new  = {f["fingerprint"]: f for f in now if f["fingerprint"] not in old}
for f in new.values():
    print(f'{f["file"]}:{f["line"]}:{f["column"]}  {f["rule"]}  {f["message"]}')
sys.exit(bool(new))
#  7 errors in the base, 9 in the ticket's tree, 2 of them new   ->  red, two lines
#  7 errors in the base, 6 in the ticket's tree, 0 of them new   ->  green
```

**Rules**

1. New means: the place has more findings of this rule than on the base, or the finding stands on a line that this change wrote
   ([FL22](../open-points-2026-12/04-frob.md#fl22)). Errors and Unresolved both count; which places are Unresolved and which are only counted says each rule
   ([D65](../open-points-2026-12/03-language.md#d65)).
2. A new one stops the ticket that brings it. There is no "land now, fix later".
3. What was there before stops nobody. On the day of the switch, each rule that still reports something gets one repair ticket. A release needs zero.
   Only the self-check can compare with the base. rustfmt, clippy, rustdoc, spelling and the structural tests cannot, so `dev-next` itself must pass them once before the switch (FN04).
4. A ticket that changes a rule lists what the rule now reports in old code. That becomes one repair ticket, or is fixed in the same ticket.
5. A new baseline row, a muted rule or an accept without its reviewer counts as a new error ([FL19](../open-points-2026-12/04-frob.md#fl19)). For a row the yes is for `baseline:TOOL.RULE.TICKET`.

<a id="fl9"></a>

## FL9. What could blind the tests is fully tested before it lands

**Question.** Is there work for which "test it later" is wrong?

**For an exception.** A change to the test setup can switch tests off, and then the full run is green because it sees nothing. Agents are known to disable tests that are in
the way (Kent Beck reports it from his own work).

**Against.** Every exception grows. If all Cargo files counted, 11% of the tickets would wait for a full run.

**Decided: a short list, 3% of the tickets.**

```bash
# C2X7QTF changes .config/nextest.toml. It lands alone, after a full run on its own branch:
gh workflow run ci.yml --ref batch/1224-1900          # --ref is its own branch here, so the changed file is the one that runs
#   tests    green   12,631 on Linux, 12,460 on Windows
#   vanished RED     3 tests of the last tested commit are gone, and the ticket does not say why:
#                      grimble-check::ui_product fires, grimble-check::ui_product silent, gob-serve::it watch::reload
```

**Rules**

1. The list: `.github/**`, `.config/nextest.toml`, `.cargo/**`, `rust-toolchain.toml`, the root `Cargo.toml`, every `build.rs`, `crates/gob-macros/**`,
   `crates/gob-mdtest/**`, `crates/gob-dev/src/ci*.rs`.
2. Such a ticket gets a green full run on its own branch. A change to a workflow needs its yes before that run, because in it the workflow judges itself
   ([FL19](../open-points-2026-12/04-frob.md#fl19)). After that it lands like any other. When `dev-next` has moved meanwhile, only the quick checks are repeated;
   otherwise it would never catch up.
3. For every batch the run compares the names of the tests with those of the last tested commit.
   A test that is gone needs a waiver with a reason and a yes, `frob ticket evidence waive K --test NAME`.
   The same body under a new name needs nothing ([FL28](../open-points-2026-12/04-frob.md#fl28)).

<a id="fl10"></a>

## FL10. The proof that a bug is fixed

**Question.** A bug ticket needs a test that fails without the fix and passes with it. That takes two builds. Who does them?

**For doing it locally** (`evidence-classes.md`, decision 7). A result in minutes, and CI has no step that can fail because of it.

**For doing it on GitHub.** 222 of the last 724 tickets were bugs, about 14 a day. That is 14 extra builds a day on the machine that has no memory to spare.

**Decided: once per batch, in a side job that holds up nothing.**

```
side job "before" of the full run on 5e7a0d3. Three bug tickets have no proof yet: K7Q2HM4, B6V1JKZ and R2N6CFT
  start from 5e7a0d3 and take out what the three tickets changed, except their tests           -> builds
  run only their three regression tests
    K7Q2HM4  frob-lease::it claim::release_after_crash     failed    proof complete: failed before, passes after
    B6V1JKZ  grimble-bind::it caps::nested_call            failed    proof complete
    R2N6CFT  frob-cli::it doctor::names_the_stale_row      passed    NOT proven: this test does not notice the bug. Back to the builder
```

**Rules**

1. One "before" build for all bugs that landed since the last run. Its list of results is uploaded like the others, and `frob sync` writes the proofs
   ([FL28](../open-points-2026-12/04-frob.md#fl28)). The step that takes the changes out is the one the design has for a single ticket (EC12).
2. It does not build: the tickets whose files the compiler names get their fix back, and it is built once more.
   Only these, and tickets that touch the same lines, fall back to the tier `added`.
3. Several fixes are missing at once, so a test may fail because of another ticket. It counts only when it reaches the ticket's own change (check S3).
   The scheduled audit (EC17) repeats a sample one by one.
4. The job never holds up "tested". A proof made on the PC shows as `passed here` and counts only where no workflow tests the branch
   ([FL28](../open-points-2026-12/04-frob.md#fl28)); nobody is asked to make one.
5. So a bug closes when its test has passed in a full run and the proof is there.

<a id="fl11"></a>

## FL11. Work done again and again

26% of the 1,366 commits since 10 December only keep things in step or repair findings. Each kind now has one place where it is done once.

| Done again and again | How often | From now on |
|---|---|---|
| repairing style, lint and CI findings after the push | 157 commits | they show before landing (FL3, FL8) |
| one `ack` commit per symbol | 125 commits, 117 of them for a single symbol | one ack per ticket, as its last commit, with the list of what was reviewed ([FL21](../open-points-2026-12/04-frob.md#fl21)) |
| regenerating pages, schemas and `docs/README.md` in every ticket | 74 commits with nothing else, 389 more that carry them; the most frequent conflicts | the quick checks write them. Builders leave them out |
| the same tests for several tickets on the same commit | 44% of the test runs for evidence (audit of 18 December) | one list of results per commit (FL6). Sharing is built |
| a second build for each bug | about 14 a day | once per batch (FL10) |
| a cold build folder for each builder, deleted at the end | each ticket | warm folders. Built on 21 December, switched off |
| building the checker's crates up to three times, then reading every file again | each run | the pinned checker (FL3) |
| testing the same commit on `experimental` and again on `main` | 14 of 188 commits | skipped when it is tested (FL5) |
| compiling because the cache was thrown out | the store is full: 10.9 of 10 GB | only the full run writes; no saved folders for fuzz, timing and cone comparison (2.2 GB) |

```toml
# frob.toml
[worktree]
target_slots = 3            # each builder keeps a warm build folder. 0 today

[land]
batch_max    = 8            # today `train_max`: the most tickets in a batch
untested_max = 24           # new (FL7)

branch = "dev-next"         # new, for [tickets] ref and [check] base, which said experimental: "on the base" now means landed (FL31)
tested_branch = "experimental"  # new: follows the newest tested commit (FL30)
```

**Rules**

1. A builder commits no generated file, and that holds for the printed blocks on pages and the exports of crunk as well, with one exception: the module lists `src/rules/mod.rs`. Without them nothing compiles.
   A new rule's page must not be needed for the first build (8E4NFRH).
   `frob.acks` is not generated. It holds what somebody has looked at, one line each, so the builder's `ack` writes it, and git keeps the lines of both tickets by itself
   ([FL21](../open-points-2026-12/04-frob.md#fl21)).
2. In a batch the lander's run writes the shared files once, on top of all tickets. That ends the most frequent merge conflicts.
3. Before a builder starts, the coordinator checks whether a ticket for the same thing is open or built.
   Among this plan's tickets alone, 18 are built and still open, and there are two sets of duplicates.

<a id="fl12"></a>

## FL12. COH001 stops judging tests

**Question.** COH001 reports a function that does two independent jobs. Is that right for a test?

**For.** "One test, one behaviour" is good advice: a failing test then says what broke.

**Against.** The rule can only force a cut, not a good name. 139 of the 667 new errors since 12 December are this rule on test code: 21%, more than any other rule causes.
To satisfy it, 240 tests were cut into 628 pieces called
`..._part_2`, `..._part_3`. 31 of the pieces now claim to test a function that only their sibling calls (counted by name), so the coverage they report looks better than it is.

**Decided: it skips test functions.** It stays as it is for product code.

```rust
// today, after the cut. All three pieces claim the same four functions; the second one calls only load_or_empty.
// frob:tests crates/crunk-gallery/src/triage/server.rs::new_token
// frob:tests crates/crunk-gallery/src/triage/store.rs::parse_status
// frob:tests crates/crunk-gallery/src/triage/store.rs::load_or_empty
// frob:tests crates/crunk-gallery/src/triage/store.rs::expand_wildcards
#[test]
fn tokens_statuses_and_missing_manifests_behave_part_2() {
    let dir = tempfile::tempdir().expect("tmp");
    let m = store::load_or_empty(&dir.path().join("absent.json")).expect("empty");
    assert!(m.entries.is_empty());
}

// after: a name that says something, and the one claim that is true
// frob:tests crates/crunk-gallery/src/triage/store.rs::load_or_empty
#[test]
fn a_missing_manifest_reads_as_empty() { /* the same three lines */ }
```

**Rules**

1. COH001 reports nothing for a function marked as a test and nothing under `tests/`. The same goes for the other languages' test functions.
   COH002, COH003 and COH004 already skip test files, COH002 and COH004 also test functions. COH001 is the only one of the four that skips neither.
2. The 43 `frob:tests` lines that belong to a sibling are removed. Nobody has to rename the other pieces.
3. The advice "one test, one behaviour" goes into the contributor page about tests.

It is a rule of the owner, who agreed on 25 December 2026 (question 2 on the first page).

<a id="fl13"></a>

## FL13. The slow lane

**Question.** What happens to checks that nobody builds on?

**For keeping them on each push.** A slow command or a broken installer is found within the hour.

**Against.** One run now has 19 jobs, seven of them for binaries, and up to 18 at the same time. GitHub allows 20.
Quick checks would stand in line behind fuzzing. Command timing alone was red in 11 of 66 runs, and in 9 of them nothing else was wrong.

**Decided: a run of its own, a few times a day, with an owner and a deadline.**

```
slow lane, every 3 hours if there is a new tested commit                    last: 18:00 on 3fa91c2
  command timing    RED   `grimble check --only DUP005` 41 s, budget 30 s    ticket V9L3BQK, owner: coordinator, due 27 Dec 18:00
  fuzz              green
  cone comparison   green
  dev binaries      green  published for 3fa91c2
  macOS             no machine from GitHub: reported, never red
release possible    no: V9L3BQK is open
```

**Rules**

1. In it: command timing, fuzz, cone comparison, the binaries of the dev channel, macOS. It uses at most 6 machines at once.
2. It runs on the newest tested commit, every 3 hours, and only if there is a new one. It can also be started by hand before a release.
3. Red opens one repair ticket with an owner and 72 hours. It never holds up a landing. While the ticket is open, no release.

---

## What this changes in decisions that exist

| Where | Today | From now on |
|---|---|---|
| owner, 9 October (`build-test-ci.md`, "Fast lands") | "test the change, not the repository, before merge; test everything after merge, and stop the line when it is red" | the first two parts stay. The line stops when a repair did not help, or at 24 untested tickets (FL7). In the code a red base already refuses on `main` only |
| `evidence-classes.md`, decision 12 and section 5.5 | the batch closes on a local run, CI confirms | the full test run closes (FL6) |
| `evidence-classes.md`, decision 7 | fail-before on demand, locally | once per batch on GitHub, in a side job; locally still allowed (FL10) |
| `rules-gate-decision-2026-12.md`, M01 (FEY9VDS) | landing runs the tests that a change reaches | dropped: one batch reaches 75% of all tests (median), so choosing saves little (FL1) |
| `throughput.md`, item 8 | the train is the only way to land | stays, but it lands through GitHub instead of local checks (FL4) |
| `build-test-ci.md`, "retries off" | `retries = 0` | one retry in the full run (FL7) |
| `security.md` 2.2 | a cache may cross runs only when its key is a secret | or when program, cache and key come from one artifact of a green full run (FL3) |

## What could go wrong

| Risk | What holds it |
|---|---|
| A ticket loosens its own check | only a run started on `dev-next` counts; changes to the checks are fully tested first (FL3, FL9). This stops mistakes and shortcuts. It does not stop somebody who uses the owner's account on purpose |
| Tests get deleted, renamed or skipped | names are compared with the last tested commit (FL9); skipped proves nothing (FL6) |
| A rule gets muted instead of obeyed | counts as a new error (FL8) |
| Somebody replaces the saved checker | it comes from a green full run on `dev-next`; no other run can write there (FL3) |
| A break stays hidden behind an older one | every step and every test reports; a red run confirms only what the failing test cannot reach (FL5, FL6) |
| Two coordinators land at once | the second push is refused, and the batch is built again (FL4) |
| A flaky test blames the wrong ticket | one retry; the blamed test must fail at that commit and pass at the one before (FL7) |
| GitHub is down | landing waits, builders go on. For an urgent repair the coordinator runs, alone on the PC and as the one exception to FL2, rule 2: `cargo dev ci --step fmt`, `--step typos` and `cargo clippy -p <crate>`. No rustdoc: it needs 4.5 GB and has crashed the PC before |
| Quick checks take longer than 10 minutes | measure in the first week. First thing to move out: `structure` |
| Code gets worse although every check is green | it does in studies: in 806 projects that took up an agent tool, complexity rose 42% (9% when the growth in size is taken out). No check here stops that. The strict self-check and small tickets help |

## Looked at and left alone

- **GitHub's own merge queue.** It builds batches and drops the failing change by itself. It works only for repositories of an organization, needs a pull request per
  ticket, and cannot write the shared files once per batch.
- **Only the tests a change can reach.** One commit reaches 14% of the tests, one batch 75%. Useful for one ticket, not for a batch.
- **No check before landing at all.** That is close to what happened since 19 December: 66 finished runs on `experimental`, none green.
- **All tests before every landing.** The Rust project does it: a run takes 2 to 3 hours, and about ten merges a day fit in, several changes in each.
  It works for a small team with very strong machines.
- **Several full runs side by side.** They would find the guilty ticket sooner and take the machines from the quick checks.
- **The remote helper** (`cargo dev ci --remote`). Good to have when GitHub is slow. Not needed for this plan.
