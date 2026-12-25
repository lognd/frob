# Tickets, landing and releases: what was still open

> **Status:** draft | **Owner:** frob | **Decisions:** FL14 to FL35, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

Twenty-two decisions that the throughput plan and the older pages had left open. The numbers go on after FL13.
Two agents argued opposite sides of each question; blind readers and writers tested the commands. The counts, the tests and the sources stand in [06-evidence.md](06-evidence.md).
Tickets, names, commits and dates in the examples are made up. **[E]** marks an estimate.
`dev-next`, `quick.yml` and `ci.yml` are the names of this repository; in another one they stand in its settings ([FL25](#fl25)).

One idea answers most of them: **git and GitHub know what happened. frob computes it and stores only what nobody can compute.**

| | Decision | In short |
|---|---|---|
| [FL14](#fl14) | A release | built, started and tested before it gets its tag; publishing only copies |
| [FL15](#fl15) | Where a ticket stands | six words are stored, three of them for the end; "landed" and "reverted" are read from git |
| [FL16](#fl16) | Taking a ticket | a claim is a commit with a number that only one worktree knows as its own. No file is ever locked |
| [FL17](#fl17) | Several computers, one ledger | unsent commands are carried out again on the newest state; there is nothing to merge |
| [FL18](#fl18) | People without frob, and the mirror | an issue and a pull request are enough; from an edited issue only title and summary come back |
| [FL19](#fl19) | A change to the checks | what gets stricter counts at once; what gets looser needs a yes from somebody else |
| [FL20](#fl20) | Tools and generated files | a tool comes from the lock file, never from the work tree, and must find a planted mistake first |
| [FL21](#fl21) | Looks and approvals | the check compares with the base; a yes is a file of its own, a no stands on the ticket |
| [FL22](#fl22) | Old debt and exceptions | one number per place that may only go down; an exception ends |
| [FL23](#fl23) | Commands | one word for one idea; 90 of 196 commands go or join another |
| [FL24](#fl24) | What a command answers | one last line of the same form; `explain` for everything; `status` never guesses |
| [FL25](#fl25) | How far a repository goes along | six levels; it starts at 0, and a level is a promise that the check holds it to |
| [FL26](#fl26) | Tickets from the model | one ticket for each thing the model still owes |
| [FL27](#fl27) | Planning | no plan can fail a check, only a false "done"; numbers live in tests |
| [FL28](#fl28) | What a test run proves | three Windows lists make one; a test that is gone or got weaker needs a reason |
| [FL29](#fl29) | What shows that a ticket is done | git says which tests came with it; `--no-evidence` and evidence by a command go |
| [FL30](#fl30) | Landing, step by step | `frob land` remembers nothing: each call takes the next step, on any computer |
| [FL31](#fl31) | Settings | each says which way is looser; what decides something stands written out in the file |
| [FL32](#fl32) | The line for users | asked for when users can notice the change, and the diff says so |
| [FL33](#fl33) | Which version judges | one exact number in the settings file; GitHub installs it, at home any version runs and says so |
| [FL34](#fl34) | Several projects in one repository | one settings file at the top, one version number, one `design/` |
| [FL35](#fl35) | A hole that nobody may see yet | repaired and tested in a private copy; one call brings it out, and the ordinary release follows |
| [Small points](#small) | Twenty more | a table |

**Words**

| Word | Means |
|---|---|
| try | the branch `try/<HANDLE>` on GitHub: one ticket's work, from the first minute to the landing |
| claim | the first, empty commit of a try. Whoever has it in their worktree holds the ticket |
| the base | `dev-next` as it was when the branch started (the merge base) |
| candidate | a commit on `release/X.Y` that may become a release |
| look | `frob ack`: "I looked at this, it is still right". A line in `frob.acks` |
| yes, no | `frob approve`, `frob reject`: a judgement by somebody who did not write it |
| listed reviewer | a person or an agent named in `frob.toml` of the base as somebody whose yes counts |
| slow lane | the run every 3 hours for what nobody waits for (FL13) |

**The way of one ticket, and who knows what**

```
             ledger (branch frob-tickets)        git (dev-next, try/K7Q2HM4)              GitHub (runs, marks)
 taken       in-progress                         empty commit with Frob-Claim
 pushed                                          a77c1d9 on the try                       quick checks: green
 landed      nothing                             4b1e90c "(cherry picked from a77c1d9)"
 tested      results, done                                                                all tests: green on 5e7a0d3
 reverted    todo again, with the commit         "This reverts commit 4b1e90c"
             \______________________________ frob sync reads all three and writes the ledger ______________________________/
```

---

<a id="fl14"></a>

## FL14. A release is built before it gets its tag

**Question.** 8 of the 13 releases of 0.533 broke after they were cut: a wheel that did not start, a crate that did not pack. The tag starts the build today. Should it?

**For building after the tag.** One workflow, one place, and it is there. **Against.** Everything that can break does so when the number is already taken.
A failure before the tag costs nothing.

**Decided: `frob release cut` makes a commit on a branch `release/0.534`; one run there tests it, builds all files and starts each of them once. Only a green run gets the
tag. Publishing then copies these files.**

```text
18:40 $ frob release cut 0.534.0
      from      3fa91c2 on dev-next: "all tests", 0 errors, slow lane green, nothing owed, all 13 epics closed and every ticket of theirs inside.
                8 later landings stay out; landing goes on
18:50 landed as 8e01f22 on release/0.534     run 5210: all tests | 9 archives, 9 wheels, each started once | 70 crates packed | slow lane
19:39 $ frob release cut 0.534.0
      run 5210  RED   windows: `frob doctor` out of the wheel does not find grimble
                nothing is public and 0.534.0 is still free. Repair it in a ticket with the label release:0.534.0, land it,
                type the same command again
20:20 $ frob release cut 0.534.0
      copied    T5R9ENC from dev-next.       run 5222 on c41d9b7
21:21 $ frob release cut 0.534.0
      run 5222  green. Tags frob-v0.534.0, grimble-v0.534.0, crunk-v0.534.0 at c41d9b7; each names the sum of the list of files
      started   release.yml on dev-next, version 0.534.0
21:24 release page: 18 files of run 5222, all sums equal, nothing compiled again
22:14 public    18 files and 70 crates downloaded as a user would: equal
22:20 $ frob release cut 0.534.0
      main -> c41d9b7.  0.534.0 is released.  The changelog and the number 0.535.0-dev go to dev-next as a batch of their own
```

```json
{ "version": "0.534.0", "commit": "c41d9b7", "run": 5222, "files": [
  { "name": "frob-cli-x86_64-pc-windows-msvc.zip", "size": 18234411, "sha256": "9f1c...", "started_on": "windows-latest" },
  { "name": "frob-0.534.0-py3-none-win_amd64.whl", "size": 18190027, "sha256": "41aa...", "started_on": "windows-latest" } ] }
```

**Exact rules**

- `release cut` keeps no state. Each call looks at branch, run and tags and does the next step, so two agents who type it start nothing twice.
- It takes the newest commit of `dev-next` with the mark "all tests" that contains every landed ticket of the milestone.
  (The ledger may call a ticket done that landed after that commit.) Also needed: no error, no open ticket that frob itself opened for a red run, for the slow lane or for a
  no to a picture or a
  text (`opened_by`, [FL30](#fl30)), every epic of the milestone closed, the fragments compile, and nothing owed.
- **Owed** is every line of `check --release`: a yes to a picture that changed (LOOK001) or to a text of a law (D60), a check that could not run yet because shots or a
  browser were missing (CK16), a `sorry` in `[market]`, each `sorry` and `planned` of the model, a thing that rests on an unproven comment (D121).
  The baseline, `accept` and `exempt` are tolerated and not owed. Every full run makes this list as well, turns nothing red with it and uploads it.
  `frob release status` prints it on any day. `release cut` refuses with `E-CUT-NOT-READY owed` before a single machine starts, so nobody learns on the day of the
  release what is missing.
- **Its scope.** What the model owes counts only inside this release: the version's line in `[vmodel.release.milestones]`, a set of tiers and roots, as the owner decided.
  A version without a line has the whole model. What lies outside is counted and stops nothing. `release status` and `milestone show` name what does not fit together, both
  ways: an epic of this version whose goal lies
  outside, and a goal inside that still owes something while its epic belongs to another version. Each comes with the line to write.
- The run on `release/X.Y` makes the list once more, for its own commit. One line in it keeps the tag back, for a patch too: copied repairs can bring a new debt.
- Whenever the newest tag is not inside `release/X.Y`, a call first takes it in with `git merge -s ours <tag>`. The content stays that of `dev-next`, but the last release is now
  an ancestor. Without this step `main` could follow only once, because the commits of a release stand on no other branch (tested).
  It also copies every landed ticket with the label of a version that was tagged since the branch began. So a patch that comes out while 0.534.0 is being built costs 0.534.0 one
  more run, and its repair is not lost in the next version.
- The branch moves only forward and only through this command. A push there runs the workflow that `[ci] build` names (here `ci.yml`) with everything of the full run plus
  archives, wheels, crates and the slow
  lane; times are measured with the files that will be published. No shared build cache.
- After a red run the repair lands on `dev-next` like every ticket, with the label `release:0.534.0`.
  The next call copies what carries that label onto `release/X.Y` with `cherry-pick -x` and starts a new run.
- **Where the copy does not apply,** or `dev-next` no longer has this code, `release cut` opens a ticket for the old line, linked to the first and with the same label, and
  prints `frob work K2 --from release/0.534`. Its try is checked against that branch and joins no batch, and `frob land K2` says so. The next `release cut` takes it in place of
  the copy, with the `-x` line of the first commit, so that nothing is copied twice. That commit is its landing.
- **Where work lands on `main`** and no second branch follows it, no branch is made either: `release cut` starts the workflow in `[ci] build` by hand on the chosen commit and sets
  the tag when it is green. `main` does not move. Only a patch makes a branch, `release/0.533` from the last tag.
- **When a machine failed and not the code,** there is nothing to copy. Then the same call starts the run once more and names the job that fell. Red a second time the answer is
  `broken`, with the address. After the tag it is the same: the call starts `release.yml` again when that stopped halfway or `public` was red, and what is public already is
  compared and left out.
- The last job writes `release.json` from the build matrix. A file that is missing makes the run red. No page or workflow counts files by hand any more.
- Without a green run there is no tag: `E-CUT-NOT-READY` with `ci-pending`, `ci-red`, `ci-unknown`, `conflict`, `owed` or `open` (an epic, a repair ticket).
  `--override K --reason TEXT` cuts although ticket K is still open. It needs a yes for `release:0.534.0:K`, which holds for this version and this ticket only
  (a yes to `ticket:K` is none). It never skips this run, because without it there are no files.
- The tag's message carries the sum of `release.json`. The tag starts nothing: GitHub would run the `release.yml` of the tagged commit, and whoever may push a tag may also
  have changed that file. So the command starts it as it stands on `dev-next` (`gh workflow run release.yml --ref dev-next -f version=0.534.0`), and the environments
  `crates-io` and `pypi` accept runs from there only. Whether a person must also click there is a setting on GitHub and the owner's choice; nothing here rests on it.
- `release.yml` compiles nothing. No green run of `release/X.Y` on this commit is `E-RELEASE-NO-RUN`, a file with another sum is `E-RELEASE-BYTES`.
  `cargo publish` packs each crate again; the sum is compared before the upload.
- The job `public` downloads everything again. The next call of the command, on a PC and not in the job (GitHub lets no job push a changed workflow file), moves `main` to
  the tag, marks the milestone as released and sends the changelog and the next number to `dev-next` as a batch.
- **The number.** `Cargo.toml` on `dev-next` says `0.534.0-dev`, and only the cut takes `-dev` off. Two things come first:
  REL004 compares the README with the newest section of `CHANGELOG.md` instead of `Cargo.toml`, and the generated pages no longer print the number (RR97YFM).
  Otherwise the first landing with `-dev` is red. All three programs print number and commit (`0.534.0+c41d9b7a1`).
  `build.rs` no longer asks for a tag. Today a development build of grimble looks like a release.
- **macOS** is built from the same commit at the same time and added when it is there. It holds up nothing; the release page says what is missing.
- **A patch** (0.533.1) is every ticket with the label `release:0.533.1`: only bugs, incidents, security and documentation, each landed on `dev-next` first and copied from
  there onto `release/0.533` with `-x`. Then the same command and the same run. Only the newest line gets patches.
  A ticket with this label lands like a repair: first, alone, and also while landing has stopped (FL7).
- **A patch needs less than a release:** its tickets stand on `release/0.533`, the run there is green, and `check --release` finds nothing there that the last tag did not owe already.
  What the model owes counts in the scope of 0.533. The state of `dev-next`, its epics and its repair tickets do not count.
- **A repair that nobody may read yet** goes the other way round, first into the patch and then to `dev-next`: [FL35](#fl35).
- A candidate takes 16 of the 20 machines for about 50 minutes **[E]**. One a week hurts nobody.
- The page `release-reuse-dev-artifacts.md` and its ticket end here: files of the dev release never become a release.

---

<a id="fl15"></a>

## FL15. Where a ticket stands

**Question.** Between landing and "tested" lie 30 to 90 minutes. What is a ticket then, may others build on it, and who notes a revert?

**For storing it** (`queued`, `landed`, `reverted` in the ledger). One place to read, also without GitHub.
**Against.** The ledger stores landings today, and nobody reads them: of 413 open tickets with a landing 412 still say `todo`.
git answers the same question in a second and cannot be out of date.

**Decided: one word out of six is stored: `triage`, `todo`, `in-progress`, and for the end `done`, `dropped` or `duplicate`. Everything between is computed from commits and
marks, the way "blocked" is computed today.**

```text
# bug K7Q2HM4; D4H9SVM needs it (blocked-by)
             what happens                                ledger says    ticket show says                            D4H9SVM may
24 Dec 16:05 taken                                       in-progress    being built                                 not start
       18:09 quick checks green on the try               in-progress    waits to land                               start from the try
       18:53 lands in batch 9c41d07 as 4b1e90c           in-progress    landed as 4b1e90c, tests pending            start from dev-next
       19:24 full run red, M3D8WXA broke it              in-progress    the same: a red test reaches it             go on
       20:26 full run green on 5e7a0d3                   done           done                                        go on
26 Dec 14:10 77d0aa1 "This reverts commit 4b1e90c"       todo           reverted by 77d0aa1, open again             not start; if started, is told
27 Dec 09:40 $ frob ticket close K7Q2HM4
             E-EVIDENCE-STALE-HEAD  criterion 1 was measured at 5e7a0d3, before the ticket was opened again at 77d0aa1. Nothing has landed for it since
```

**Exact rules**

- A commit names its ticket in the first line, `(ticket <ULID>)`, or in the trailer `Frob-Ticket:`. Where both stand, the trailer counts.
  In the quick checks every commit of a try must name the ticket of that try; one that names only another ticket must also stand on that ticket's own try.
  A test that went, a public change and an exception count for the ticket of the try, whatever the commit says.
  A revert need not name one. Nor does `chore: generated files`, but it may hold only files inside `writes` (FL20) and lowered numbers of the baseline; anything else in it is an Error.
  Commits below a claim made with `--here` (FL18) count for the ticket of the claim, unless they stand on the try of another open ticket. The lander writes `Frob-Ticket:` into them.
- **A revert.** The line `This reverts commit <OID>` is read before the first line, because git copies the old first line, ticket and all, into the new one.
  Commit OID then counts as not landed. The line counts only when the change is the exact reverse of that commit
  (`git patch-id` over both without their neighbouring lines, `-U0 --no-prefix`; tested). If it is not, the ticket in the copied first line does not count either:
  the commit needs a `Frob-Ticket:` of its own, and the old ticket shows "partly taken back by 77d0aa1". A revert of the revert is a landing of the ticket, at its own commit.
- The lander picks with `git cherry-pick -x`. So each landed commit says where it came from, and the close finds it although its id is another one.
  `git push --atomic` moves `dev-next` and deletes the tries of the batch in one step, each only while it stands at the commit that was checked.
  If one has moved meanwhile, git refuses the whole push; it is repeated and that branch is kept.
  A single try on a `dev-next` that has not moved lands as it is, with its claim, and the close finds it by its own id.
- **A mark counts only with its run.** Whoever may push can also set the status "quick checks" by hand. So the mark carries the address of the result that its run uploaded
  ([FL30](#fl30)). It counts when that run is one of the workflows that `[ci]` names (here `quick.yml` and `ci.yml`), was started on the branch that work lands on (in the case
  of FL9 on the ticket's branch) and the result names this commit. For `release cut` alone a run also counts that a push to `release/X.Y` started, when each commit there that
  touches `.github/` is a copy from `dev-next`, stands in the last tag, or has its yes (FL19).
  One function checks that for the views and for the lander.
- `ticket show`, the lists, the board and the close ask one function. It reads the fetched `dev-next` and keeps its answer for that tip.
- **A try may join a batch when its quick checks are green.** A criterion that nothing shows yet holds up the close, not the landing. So a changed model can land first,
  while each `sorry` and `planned` in it waits for the ticket that owns it (FL26). When a listed reviewer says no to `ticket:K` after the landing, that is treated like a red test:
  a repair within 30 minutes, or a revert (FL7, rule 4). A yes to `ticket:K` or a new green commit of K ends it. Anybody else's no is a comment by then.
- **Accounted for** means: each criterion has a test that passed, a yes from somebody else, or the name of the test or reviewer it still waits for, or it needs only the
  landing (FL29, first row).
- **A blocker is met** when it is done, when it is accounted for and has landed, or when it is accounted for and its try is green.
  Only one may be in that last state, and its try must hold what the others have landed; otherwise there is no commit to start from.
  A half-finished one goes on blocking. So does one that GitHub cannot be asked about, and one that was dropped:
  `frob next` prints `K waits for D, dropped: REASON` and two lines to choose from, `frob ticket unlink` and `frob ticket drop`. A duplicate hands over to the ticket it names.
  After a revert it blocks again whoever has not started; who has started gets a line in `ticket show` and from `frob sync`.
- `frob sync` writes the close, in whatever clone runs it first. When GitHub cannot be read, nothing closes and the view says how old it is.
- **Opened again** is one event with the commit (`head`). Only work after that commit counts, and only results that hold it. Today a reopened bug can be closed with its old proof.
- **A red base** stops nobody by itself ([FL7](../throughput-2026-12/01-design.md#fl7)), also when work lands on `main`.
  When ordinary tickets do wait, and what a repair is, stands in [FL30](#fl30).
- **Too big?** `frob ticket split K --criterion 3 --reason TEXT` moves a criterion, word for word, into a child with the same type and parent.
  The child needs the stricter of two: what its own type and points ask, and what K asked at the moment of the split; otherwise splitting would lower the bar.
  Nothing is stored for that. The link `split-from` names K, the ledger knows what K was on that day, and `ticket show` says
  `needs a reviewer: split from K7Q2HM4 (5 points)`. Only `ticket split` writes this link; `ticket link` and `unlink` refuse it.
  What waited for K waits for both. K can close on the rest. To drop the child takes a yes, because a criterion would go.
- **How a ticket ends.** `done`. `dropped`, with a reason. `duplicate`, which names the other ticket in the same event. No second field says how it was meant:
  "done, wont-fix" was read as "built" by four of four. `open` and `closed` are words for lists and stand in no ticket.
  Dropping needs the yes to `ticket:K` when K has landed something, or when it has been a bug, an incident or a security ticket at any time since it left `triage`;
  otherwise it would be the short way around every criterion. `duplicate` asks in the same cases. An epic with an open ticket below it cannot be dropped, and one without a ticket
  below it, or whose tickets were all dropped, is a line in `frob next`. `ticket reopen` leads to `todo`.
- **Landings from before.** Of 2,532 tickets with a landing in the ledger, commits name 297 in a form that is read here, and 674 in no form.
  So the conversion writes those commits that lie on `dev-next` (2,386) once into their tickets, `landed_before = ["<commit>"]`, and they count like a commit that names the ticket.
  For work that no commit names it also reads a typed list, `TICKET = COMMIT`.
- Gone: the word `in-review`, the field `outcome`, the mark `queued`, `require_base_green`, `--override-base-ci`, the `land` event, the column "ready to land", the labels
  `blocks-lands`, `train-red`, `train-evicted`, `block_on_unknown_ci`.

---

<a id="fl16"></a>

## FL16. Taking a ticket

**Question.** Two agents on two computers take the same ticket in the same second. Who has it? And may two tickets touch the same file?

**Tested.** Today a claim is a branch at the tip of `dev-next`. Two clones that push it at once **both** get "ok":
the second push finds the same commit and is "up to date". With one empty commit of its own per claim the second is refused; of 20 at once exactly one won.

**For locking files.** Two agents who rewrite one function do the work twice. **Against.** 339 of 674 tickets landed since 10 December changed a file that another ticket
landed within the same hour, and all of them landed. A lock would have held up half of the work.

**Decided: the claim is a commit with a number that only one worktree knows as its own, and no file is ever locked. An overlap moves a ticket to the end of the list and is shown.**

```text
# computer A                                                      # computer B, half a second later
$ frob work K7Q2HM4                                               $ frob work K7Q2HM4
claimed K7Q2HM4: try/K7Q2HM4 starts at b41c09e                    E-CLAIM-LOST  held by "fix-3" since 10:04, last push 10:04
                                                                    another ticket:  frob work --next
$ git log -1 --format=%B b41c09e
chore: claim (ticket 01MB4T0P5E9R3S6V8WXK7Q2HM4)
                                                                  $ frob work --next
Frob-Claim: b3:5f0c91d2e7a4   # digest of the number              claimed M3D8WXA "Receipt shows the wrong currency"
Frob-Agent: fix-3   [skip ci]   # shown, never compared             passed over: T5R9ENC, same files as K7Q2HM4 (src/refund/api.rs)

$ frob work T5R9ENC                                               # taken by name: files in common never refuse
claimed T5R9ENC. Same files as K7Q2HM4 (fix-3): src/refund/api.rs. If both change one place, the later one leaves its batch
```

**Exact rules**

- `frob work` puts one empty commit on the newest `dev-next` and pushes it to `try/<HANDLE>` only if that branch does not exist. The commit holds the digest of a fresh number,
  never the number itself, so nobody can read it there.
  A new branch means yours. The batch leaves empty commits out. Other kinds of branches, `ticket/`, `claim/` and `parked/`, go. The commit also says `[skip ci]`, so a claim starts nobody's
  workflow; `frob next` names one that runs on every pushed branch and prints the line that leaves out `try/**`.
- **Mine** means: the newest `Frob-Claim` on GitHub is the digest of the number that `frob work` wrote into this worktree's own git folder before it pushed.
  That the branch contains the claim is not enough: a ticket started on top of it and a reviewer's checkout contain it too (tested).
  Computers and names are never compared, because two agents may share both.
  So a crash and a second try find their own claim. Only pushing to the try needs the claim. Comments, criteria and evidence are open to everybody.
- **A claim stops nobody on their own computer** (the owner's ruling). `frob work K --without-claim --reason TEXT` starts beside somebody else's claim, also without a connection.
  Nothing changes hands. The first commit has a number of its own, says `Frob-Without-Claim: <digest of that claim>` (offline the one seen last, or `unknown`) and the reason,
  and is pushed to `try/<HANDLE>.2`, or the next free number. For sending, checks and landing it is a try like any other; only `try/<HANDLE>` says who holds the ticket.
  A batch takes one try per ticket, that one first; `frob land K.2` takes the other. The holder sees it in `ticket show`, and the landing prints whose claim it was.
  What lands first counts, and what is left over stands in `frob next`. Not for an epic.
  It holds for this one claim. No setting switches it on for good, `--next` never does it, and only one message offers it, the one to a computer that slept (below), because it is
  meant to be rare.
  (The word is tested: `--anyway` was read by four of four as "the ticket is mine now", `--shared` and `--beside` as "we both hold it".)
- Moving to another computer and taking over from somebody else are one act: `--steal --reason TEXT` fetches the branch and puts a new claim on top, if the tip is still the
  one it read. What was pushed is not lost, and the old holder's next push is refused.
- While a claim is younger than its idle time, `--steal` is `E-CLAIM-NOT-IDLE`, and no message offers it;
  otherwise two agents who follow the last line they read take the ticket from each other in turns.
  How long a claim has been idle is measured from the moment this clone first saw that commit, never from a date that another computer wrote (the owner's ruling as well).
  The way past it is the number of the claim (`--steal 01MB4T7A2C4E6G8J1M3P5R7T9V`). `frob ticket show K` prints it only in the worktree that holds the ticket, so on your own
  other computer.
- `frob ticket release K` puts `Frob-Claim: none` on top and then writes `todo`; if the second step is missing, any `frob sync` writes it, because the claim decides and the
  ledger follows. The try stays, joins no batch, and the lists say `free, 3 commits on try/K from fix-3`; the next one builds on it. Only the holder can give back.
  Once K has landed there is nothing to give back. When its try is green the answer is `waits to land: frob land K`; with `--reason TEXT` it is given back all the same.
  A claim without a push for longer than `[claims] idle_days` (3; for an agent's claim `agent_idle_hours`, 4) is a line in `frob next`.
  While a green try waits for a reviewer or for the landing the clock stands still, for at most 14 days. A try that had to leave its batch is not green any more, so its clock
  runs. The other settings of `[claims]` go.
- `frob sync` pushes a try only when the newest claim there is this worktree's, the local branch has a commit of its own, and the ticket has not landed since that claim.
  It puts the new commits on top of the one that the run has added there (generated files); after a rebase it drops that one, because the next run writes it again.
  It pushes with a lease on the tip it has just read.
  Without the first three conditions it would bring back old work and deleted branches (tested). Nobody types `git push --force` any more.
  It never rebases: a new commit has no checks yet, so a green try would lose its green. Only a ticket that had to leave its batch needs that, and `frob land` prints the line.
- **A computer that slept** wakes up, and the ticket has another holder. `frob sync` sends none of its commits and says so: `K7Q2HM4 is fix-7's since 16:05. 3 commits here are not
  sent`, with two lines to choose from: `frob work K7Q2HM4 --without-claim --here --reason TEXT`, which takes them along to `try/K7Q2HM4.2`, or
  `git reset --hard origin/try/K7Q2HM4`, which drops them.
- **An epic can be taken too**, as the owner decided: whoever takes the parent takes what lies below it.
  `frob work EPIC` pushes the claim to `try/EPIC`, a branch that never holds code, and takes the first free ticket below.
  In other clones `frob work --next` passes over the open tickets of that epic, later ones too, and says so:
  `passed over: 10 tickets of epic R8WQ41D (fix-3, last push 40 min ago). One of them all the same: frob work K`.
  A ticket taken by its name is not refused because of an epic, but below somebody else's epic `frob work K` asks GitHub first, and its claim also names the epic's claim and how
  long that had been idle. Without an answer this one call is refused: what cannot be read is not free.
  The number of an epic's claim stands in the git folder that all worktrees of the clone share, because its first worktree goes with its first ticket.
  Claims that the holder makes below it repeat this number, and only pushes to such tries keep the epic's claim alive. After the idle time it has ended;
  that is computed, nothing is written, and `frob work EPIC` works as if it were free.
  `--steal` and `ticket release` work as for a ticket, and `ticket show EPIC` says who works on what below it.
- Without a connection `frob work` goes on and says "not claimed yet". Whoever pushes first has it; the other one's commits stay in the local branch.
- A ticket that needs another one starts from that one's try as soon as it is green (FL2). If the lower try changes, the upper one is told the `git rebase --onto` line.
  The lander leaves out a try that holds commits of a ticket which is neither landed nor earlier in the batch. Tickets that share one commit count as one here.
- The limit on tickets in progress is off in a new repository and counts this clone only. It protects this computer, not the project.
- Files that everybody adds to stand in `[land] shared_files` (today `[lease] shared_files`), the model file among them.
  A lock file is taken from the base and completed by its package manager, as today. In the others both blocks stay, in batch order, when two tickets add lines at the same
  place. Anywhere else the later ticket leaves the batch.
- **What is left over.** A ticket closes on what has landed. A commit on its try, or only in the holder's worktree, that is no claim, not empty, more than generated files and has no
  copy on the landing branch is left over. `frob next` shows it to the holder, and to everybody when the claim is idle or gone. After the landing the holder is the
  worktree whose git folder has the number of the claim. Two lines to choose from: take it away (`git push origin --delete try/K`; when it lies only in a worktree,
  `git -C PATH reset --hard origin/dev-next`), or keep it under a ticket of its own (`frob ticket new ...` and there `frob work K2 --here`).
  After a revert a try of K that does not hold the revert joins no batch;
  otherwise it would bring the broken change back.
- **Look again** when in two weeks more than 1 batch in 10 loses a ticket to a conflict. Then `frob work K` asks for a reason when files overlap.
- Gone: the word lease with its table and codes (two tickets in one checkout are `E-WORKTREE-TAKEN`), `--wait`, `queued`, `--no-land`, `land-exempt`, `E-DONE-UNMERGED`, the
  lease events in the ledger, `--reclaim`, names that mean the same
  person, the limits per person and per day.

---

<a id="fl17"></a>

## FL17. Several computers, one ledger

**Question.** Two clones change the same ticket without a connection. What happens when both send?

**For merging.** Each side's change is kept, nobody types anything twice. **Against.** We would write and guard merge rules of our own.
The merge of 8 November left seven conflicts on four tickets, and no command can clear them.

**Decided: the ledger never holds a conflict. git refuses the second push, and frob carries out the unsent commands again, one by one, with all their checks, on what is there now.**

```text
ada  (offline since 09:00) $ frob ticket update K7Q2HM4 --remove-acceptance 2 --reason "the bank retries by itself"
ada                        $ frob ticket update K7Q2HM4 --priority low
ben  (offline since 09:00) $ frob ticket evidence add K7Q2HM4 --test 'refund::retries_twice' --accepts 2
                           for 2: "at most 2 retries". The next full run answers          # stored with the words, not with the number 2
ben                        $ frob ticket update K7Q2HM4 --priority high

ada$ frob sync             sent 2
ben$ frob sync             sent 1.  not applied: 1
       ticket update K7Q2HM4 --priority high (typed 09:41)   E-FIELD-CHANGED  it was `normal` when you typed this; Ada set `low` at 09:16
       the line stands as a comment on the ticket
$ frob ticket show K7Q2HM4
  1 [ ] refunds once
  2 [ ] the mail names the shop                           # today Ben's proof would have moved to this one: it is number 2 now
  removed "at most 2 retries"  (Ada, 09:14)               1 record: refund::retries_twice.   needs a yes before the ticket closes
```

**Exact rules**

- Refused push: fetch, take GitHub's branch as it is, and run this clone's unsent commands on it in their order.
  A field or a state changes only if it still has the value that the command saw, a link only if it closes no circle.
  Comments, evidence, answers and new list entries are always taken; evidence for a criterion that is gone stays on the ticket and proves nothing.
- **What is there already is done.** If what a command wanted stands in the new state, there is no event and no comment, only `already=2` in the last line.
  What `sync` works out itself (closes, reopenings, carried answers) is never repeated but computed anew.
  Otherwise two clones that sync at once would leave "not applied" on every ticket of the batch.
- **The order of events does not hang on anybody's clock.** The time in an event's id is the later of two:
  this computer's own, and the newest event on the branch plus a millisecond, at the first write and at every repetition. Only the ids say the order;
  `at` keeps when it was typed. A repeated `ticket new` keeps the id of its ticket, because commits and `try/` carry it already.
- **A force push loses nothing.** `sync` takes GitHub's branch only when it contains the tip this clone saw last.
  Otherwise it is `E-LEDGER-REWRITTEN`, with the command that puts the missing commits back. (Tested without this rule:
  one forced push from an old clone took away 6 of 7 events, and nobody was told.) TICK011 asks GitHub whether force pushes are switched off, now also for `dev-next`;
  `frob next` names every done ticket whose landed commit is no longer in `dev-next`, with `frob ticket reopen K`.
- What no longer fits is one comment on the ticket with the command, its time and the code, and one line on the screen. Nothing is left open.
- Lists (criteria, labels, scope) store what was added and removed, never two whole lists.
- **A criterion is named by its words** (a short sum of the text). `--accepts 2` is still typed; the answer repeats the sentence. Rewording is one removed and one added.
- Removing or rewording a criterion needs a reason and, before the ticket closes, a yes from somebody else (`approve ticket:K`). This replaces the rule that compares who holds the ticket.
- **One number for the form.** The file `.format` at the root of the ledger holds a number and the first release that reads it.
  With the right number an unknown key is an error. A test compares the number with the description of the form, so nobody forgets to raise it.
  Every ticket that changes what the ledger stores raises the number and brings its conversion along.
- **A newer program reads an older ledger** by converting it while it reads, with the same functions that `frob ticket repair` uses. It has to: the checks on `dev-next` run
  with the program of that commit. It writes nothing into such a ledger; the answer is `E-LEDGER-FORMAT` with the line `frob ticket repair`.
- `frob ticket repair` writes the new form in one commit, and only up to the form that the version in the settings file of the landing branch reads ([FL33](#fl33)), once the files of
  that version are published for every system. So nobody is locked out by one person's newer program.
  From then on an older program reads and writes no ticket: `E-LEDGER-FORMAT`, with `frob self update`, or `--nightly` until a release knows the form.
  A conversion goes one release after `ticket repair` has written a newer form, not by its number: many tickets raise the number before the first repair writes all their steps at once.
- **The old events** of the kinds that go are 4,196 of 37,170. Landings become `landed_before` (FL15), the reasons of 675 closes without evidence and of 976 without a
  changelog line become comments, 12 others go.
- **`ticket doctor` only reads.** It reports what no right ledger can hold: a file that cannot be read, an unknown key, two tickets with one id, a change that does not
  start from the value before it, a link or a parent that does not exist, a circle. One of these is exit 1, and `ticket repair` mends it, also today's 7 conflicts and one
  lost event. It has no baseline, and the full run does not call it, because such a fault belongs to no commit; `frob sync` runs it after each fetch and prints one line.
  What is true and unwelcome is a line in `frob next`.
- A program from before this decision knows no number. So everybody updates once before the first conversion, and that commit waits for the owner's word.
- Gone: the merge driver, `ledger merge`, the conflict state, tickets inside the code branch (`ref_mode = "branch"`).

---

<a id="fl18"></a>

## FL18. People without frob, and the mirror on GitHub

**Question.** Somebody who does not have frob finds a bug and repairs it. And somebody edits an issue that frob wrote. What reaches the ledger?

**For letting them use tickets too.** One form for everybody. **Against.** 9,918 commits in 15 days: a fork's copy of the ledger is out of date within minutes.
And what a stranger's copy says about tests proves nothing here.

**Decided: an issue and a pull request, as in every repository. Whoever lands it makes the ticket. The mirror writes issues and reads two things back: the title and the summary.**

```text
# a pull request (413) for issue 412, from outside. Somebody who may push takes it over:
$ frob ticket new --type bug --caused-by unknown --alias '#412' --parent 71J4ADM --title "Refund runs twice when the mail server is down"
Q4V8N2C  todo
$ gh pr checkout 413 && frob work Q4V8N2C --here
claimed Q4V8N2C on top of the 2 commits here; their author stays            # pushing them to try/ is the decision to run them
# when it lands, the lander writes "Frob-Ticket: ..." into both commits, closes 413 with the landed id, and the last commit says "Closes: #412"

# Lee, who has write access, edits the text of issue 812, which frob wrote: "twice" becomes "3 times", and writes [x] in front of a line
$ frob ticket list --category triage
K7T2M9Q  1 change from GitHub (issue 812, Lee, 14:02)
$ frob ticket triage accept K7T2M9Q
taken over   summary, 1 line:  a refund is tried 3 times, then it goes to a person
not taken    the [x] before "the mail names the shop": only evidence ticks it
```

**Exact rules**

- Nothing makes tickets out of issues by itself, so no stranger fills the ledger. The mirror writes no second issue for a ticket with an alias of the form `#412` (other
  aliases are old numbers), and it never writes to an issue it did not create.
- Without the right to push it is `E-CLAIM-NO-PUSH` and nothing is queued. A pull request without a ticket is fine until somebody lands it.
- **Foreign commits bring no rights along.** GitHub runs the workflows as they stand in the pushed commit, with this repository's secrets. So `frob work K --here` stops before its
  first push while commits of somebody else change `.github/**` or `.gitlab-ci.yml` (with what it includes) without a yes to `config:FILE`. It stops too while a workflow of the
  base runs on pushes to `try/**`, and prints the line that leaves them out. One's own commits are not concerned.
  A yes (`frob.reviews/`) or a look (`frob.acks`) in a commit below such a claim counts for nothing and does not land; the answer says how many were left out.
- **An edit waits in the ledger** as one event of the kind `proposal`: issue, field (title or summary), GitHub's id of the revision, a sum of the new text, the number of
  the editor's account (never a name, because the ledger is public), the time. The newest one of a field is open until somebody accepts, declines or snoozes exactly that
  revision; it never runs out.
- `accept` takes exactly the revision that was seen; when several things of a ticket are open it asks for `--revision R` or `--ticket`.
  It asks GitHub's own history for the text (tested: the history returns the full text of each revision) and compares it with frob's last text.
  If the ticket has changed at the same lines, both are shown and nothing is written.
- Accepted are the title and the lines under "Summary". Headings, criteria, evidence, links and labels are put back and named.
  Anybody who may write tickets may accept, agents too, also the one who made the edit: they could type `ticket update` just as well.
- **Another project that uses frob** and finds a fault in it writes an issue, like everybody. Without GitHub, or for many reports at once, it keeps one growing file
  `to-frob.jsonl`, and here `frob ticket import --from shop FILE` takes it in. That is not the import for one's own file (FL24): only new reports are read, line by line,
  and each waits in `triage`. A parent, a link, a label, a priority and every other command in it are refused by name, so that no stranger's sentence becomes an agent's task.
  Each line has an alias of the form `shop:12`, never `#412`. Known lines are `already`; one that changed or is not clean is named and skipped, and the others go in.
  There is no `frob feedback`: the plan for it had 23 points, and all the reports of one project so far became 11 tickets, typed on one day.
- **No key of our own.** GitHub says who created an issue. `[mirror] bot_ids` names our app by GitHub's number, never by its login, because a login can change hands;
  a token of any other account is `E-MIRROR-NOT-BOT`.
  An empty list writes nothing: `E-MIRROR-NO-BOT`, a red job, and the finished line with the number of the account whose token it holds.
  `FROB_MIRROR_KEY`, `kid`, the signature in the text and the ring of keys go. Which ticket an issue belongs to is read only from its last line, and `frob:v1` is taken out
  of a ticket's own text, so that no text can point at another ticket.
- **No other target.** Only the workflow writes issues, only into the repository it runs in. `[mirror] repo` and `--repo` go. A deleted issue is written again with an input of the workflow.

---

<a id="fl19"></a>

## FL19. A change to the checks

**Question.** A ticket adds a linter, raises a limit, or edits the script that checks licences. Which version judges that same ticket: its own or the one on `dev-next`?

**For `dev-next`'s.** Nobody can profit from a loosening of their own. **Against.** The linter it adds would first run after the landing and be red for everybody.
And an honest change of a limit would need two landings.
A second job that tries the ticket's own version doubles the run and gives two answers.

**Decided: one run, one rule. What a ticket adds or makes stricter counts in its own run. What it makes looser, takes away, or what nobody can tell counts only with a yes
for exactly this change; until then the version on the base judges.**

```text
# ticket H2J9TQE: adds oxlint, lowers one limit, raises another, and "speeds up" the licence check
frob.toml:88    + [[check.tool]] oxlint                         new program     not started: vet:oxlint@1.30.0 needs a yes
frob.toml:140   rules.NEAT002  max_params    5 -> 4             stricter        judges now
frob.toml:141   rules.NEAT001  max_lines    40 -> 60            looser          40 judges.  GATE001: 3 findings would stop
tools/licences.mjs:41   - process.exit(unknown.length ? 1 : 0)  nobody can tell
                        + process.exit(0)                                       dev-next's script judges.  GATE001

$ frob approve vet:oxlint@1.30.0 config:rules.NEAT001 config:check.tool.licences --review
rev-a   approved   vet:oxlint@1.30.0
rev-a   approved   config:rules.NEAT001                "report pages are tables; 60 fits the three that exist"
rev-a   rejected   config:check.tool.licences          "it now ends with 0 whatever it finds, and the ticket asks for speed"
# the builder puts the exit code back. In the next run, in this same ticket, 60 judges and oxlint starts. Nothing is left behind that has to end
oxlint   39 findings, 3 in this ticket's files.   36 old: repair them, or  frob baseline adopt LOG001 --ticket M2F7RDX --reason TEXT
```

**Exact rules**

- "How we check" is: the version of the programs ([FL33](#fl33)), the settings, what a rule reads from crunk's brief ([CK6](01-crunk.md#ck6)), the rules, the packs, the
  tools with their own settings files, the scripts a
  stage starts, the commands that write generated files, the list of reviewers, and the files that could blind the tests.
- **That last list ships with the program,** one row per tool: `.github/**`, `.gitlab-ci.yml` with what it includes, `.config/nextest.toml`, `pytest.ini`, `conftest.py`,
  `playwright.config.*`, `vitest.config.*` and so on. `[ci] needs_review = ["tools/run_tests.py"]` adds a project's own files; FL9, rule 1 names those of this repository.
- Each setting says in the code which way is looser: `more`, `less`, `added`, `removed`, `any`, or `free`. One that does not say it does not compile.
  `free` asks nobody: a setting that stops nothing (`quiet_below`), or a limit that only ends a slow run (`timeout_secs`). How it is sorted and what is compared: [FL31](#fl31).
  A higher time budget (`budget_ms`) is looser.
- **Rules and packs:** every change to the text of a rule that exists needs a yes (D56). The run judges the same code with both versions and shows the reviewer what starts
  and what stops. That the result is the same proves nothing: an exception for a folder that does not exist yet changes no result today.
  A new or changed row of the project's own pack needs the yes `pack:own`, because one row can make a call look harmless. The packet shows the calls it answers for and what falls silent.
- A script counts with everything in its folder. The stage must name the program that judges: `npm run`, `make`, `sh -c` and a cargo alias are refused, because what they do
  stands in a file that any ticket may edit.
- Always from the base until it has landed, also with a yes: the list of reviewers, `[land] untested_max` and the workflows.
  A changed workflow needs its yes (`config:.github/workflows/ci.yml`) **before** the full run of FL9, because in that run it judges itself: a `ci.yml` without the test step would be green.
- The pinned checker always runs. For a ticket that changes a rule of the program the checker built from its own tree runs as well, and what only that one finds counts too.
- The yes holds for exactly this old and new value. After the landing both are the same and nothing asks again. The reason stays in the approval.
- grimble and crunk alone do the same against `--base`. If the base lists no reviewer, nothing waits (FL21) and every run prints "3 settings are looser than before, nobody has looked".
- `frob config diff --base origin/dev-next` shows the table before the push. A missing yes is GATE001 and counts in `errors=` like any other finding.
- **What is judged is what git tracks,** also when an ignore file names it, and `.ignore` is not read. A tracked file that `.gitignore` names is CFG004, an Error, because tools from
  outside would pass over it. New files under an `exclude` that stands there already are counted in the last line (`excluded=3`) and shown to the reviewer.

---

<a id="fl20"></a>

## FL20. Tools and generated files

**Question.** Which copy of ruff or oxlint runs, how does frob know that it understands the answer, and who writes files that nobody writes by hand?

**For the copy in the work tree** (`node_modules/.bin`). It is the version the editor uses. **Against.** Every ticket can replace it.
**For a version range in the description of the tool.** Simple. **Against.** It proves nothing: a tool that renames its rules inside the range is silently clean.

**Decided: the lock file says which version, the package manager brings it into a folder outside the work tree, and before the real files the tool must find a planted mistake.**

```toml
# tools/oxlint.toml, one small file per tool, shipped or in a pack
name         = "oxlint"
package      = "npm:oxlint"
version      = "1.30.0"                      # used only when the project's lock file does not name it
args         = ["--format", "sarif", "."]
parser       = "sarif"
inputs       = ["**/*.ts", "**/*.tsx", "**/*.js"]
config_files = ["**/.oxlintrc.json"]         # part of "how we check" (FL19)
id_map       = { "eslint(no-debugger)" = "LINT001" }
detect       = ["**/*.vue"]                  # only where the language does not say it. `init` and `next` suggest the tool, they start nothing
exit         = { success = [0], findings = [1] }
[example]                                    # the planted mistake. It takes the place of a version range
files = { "x.js" = "debugger;" }
finds = ["eslint(no-debugger)"]

# frob.toml
[[check.tool]]
def = "oxlint"                                # if need be also `args`, `dir`, `timeout_secs`
[generated.api_types]
command = ["openapi-typescript", "backend/openapi.json", "-o", "web/src/api/gen/schema.ts"]       # a program from the lock file
inputs  = ["backend/openapi.json"]
writes  = ["web/src/api/gen/**"]
[generated.tls]                              # nothing here can make it
writes  = ["deploy/tls/server.pem"]
tracked = false                              # not in git; looked for only in a release
because = "the deploy job writes it from the secret TLS_CERT"
```
```text
TOOL001  unresolved  oxlint 1.42.0 did not report the planted mistake: expected eslint(no-debugger), got eslint/no-debugger. 214 files not judged
not_run  clippy: rust-toolchain.toml says 1.98.0, this machine has 1.97.0
GEN001   error       docs/reference/rules/DUP001.md was edited by hand. `cargo dev gen rules` writes it
```

**Exact rules**

- The version comes from the base's lock file, installed frozen and without install scripts. A tool that the ticket adds or moves to another version comes from the ticket's
  lock file. It starts only after its `vet:` yes; until then one line says "not started, needs a yes".
  A tool in no lock file starts at one exact version through a launcher in an empty folder.
- **A description has one source:** `package` (`npm:`, `pypi:`); `archive`, an address with `{version}` and `{target}` and one sum for each target (cargo-deny, cargo-shear,
  typos), never compiled here; `toolchain`; or `command`, a script of the project. Twelve ship today; clippy and those three are new. A `tools/NAME.toml` with the name of a
  shipped one does not load. The project's own arguments stand in its row (`args`), not in a copy of the description, and the planted mistake runs with them.
- **On your own computer** nothing that a repository brings along starts before you have typed `frob trust` once in this clone.
  The files of the repository cannot say yes for you. From then on what has landed on the default branch may start; what a branch adds may not (`security.md` 2.3 and 2.4 stay).
  The command lists every program that may start, says "on this computer, for this clone, also as they change on `origin/main`", and asks once.
  Only a person on a terminal can answer: there is no `--yes`, and an agent gets `E-TRUST-NEEDS-HUMAN` with the sentence for its user;
  `--dry-run` prints the list for agents too. One note in the clone's own git folder holds for all three programs. Without a remote it holds for this commit only. `--revoke` takes it back.
  A workflow has no terminal. There `frob trust --base REF` stands as a step before `frob check --base REF` and allows what the base has; `init --with ci` writes both.
  That form writes no note and holds for this job only. Without the variables of a CI runner it is `E-TRUST-NEEDS-HUMAN`.
- A tool is never started from inside the work tree, and there is no way around it. Two exceptions:
  the project's own scripts, which FL19 judges, and its own generator (`cargo dev gen`, allowed as a `command` under `[generated.NAME]`), which runs only in the job
  without rights.
  Toolchains (cargo, go, dotnet) come from the machine and must have the version the repository names.
- Not there or the wrong version: the check did not run. That is no finding, stands as `not_run=` in the last line, and without it there is no mark ([D65](03-language.md#d65)).
  On a PC this stops nobody where CI runs the checks. The planted mistake not found, or an answer that cannot be read: **TOOL001**, Unresolved. "Optional" tools do not exist.
- Tools from outside run before anything of the ticket is compiled, so no build script can touch them. The exception is a tool that reads what a build writes (`tsc` after
  `wasm-pack`): when its `inputs` fit the `writes` of a `[generated.NAME]` with `tracked = false`, that command runs first and the tool after it, both in the job without rights.
- `[generated.NAME]` has `command`, `inputs`, `writes`, `tracked` and `because`. No file belongs to two of them.
  A new command, another one, or a wider `writes` needs a yes (`config:generated.NAME`): the run commits what the command writes, and nobody reviews generated files.
  So it names its program, and `npm run` is refused here too.
- The run before landing makes the files, in a job without rights, and commits only what lies inside `writes`, as the base has it, or as the ticket has it once it has its
  yes. Builders leave them out (FL11).
  The full run makes all of them again and compares: a difference there means that `inputs` is not complete.
- **A part of a page can be generated too:** a block that a program prints between its two marks, and an export of `[crunk.export]`. The run writes them, GEN001 compares that part
  only, and builders leave both out.
- **The command runs without network.** Its tools are fetched before, from the lock file. What else it needs from outside is a file in `inputs`.
  Otherwise the same commit gives another file tomorrow, and the full run is red for everybody.
- **GEN001** has three cases: no command writes this file, the file differs from what its command writes, a file that must exist does not. No sums are stored.
  Each pattern in `writes` must fit at least one file, so a build step that deletes the bundle shows.

---

<a id="fl21"></a>

## FL21. Looks and approvals

**Question.** `frob.lock` has 595 rows. Each says "somebody looked at this". 325 of them were written in three moments, about one batch in four would hold two tickets that
touch the file, and of the 98 review files 51 are named by no row and none says what it approves. What must be stored?

**For storing each look.** The file answers "what is confirmed here?" by itself. **Against.** Almost all of it repeats what git has: whether a thing changed since the base.

**Decided: the check compares with the base. What did not change asks nothing. What is new or changed asks once: a look, or a yes from somebody else. A look is a line in
`frob.acks`; once the change has landed it says nothing any more, and the next look takes it out. A yes is a file in the change.
A no stands on the ticket, where a builder cannot delete it.**

```text
# frob.acks: one line for each look
{"item":"contract/sibling_document", "section":"docs/design/shared/sibling-contract.md#3-the-document", "state":"4be1c0d2", "because":"only the number went up, section 3 shows none"}

# frob.reviews/9c04b7e1d2aa.json: one file for each yes, here broken into lines. Its name is the digest of its content
{"by":"agent:rev-a", "decision":"approved", "claim":"starts the listed reviewer", "packet":"7be2e1d4",
 "about":[{"subject":"grant:process.spawn()", "fingerprint":"places=crates/frob-ack/src/review.rs::run_reviews;until="}],
 "answers":{"needed":"yes, `approve --review` cannot work without it", "narrower":"no, the program stands in the list of reviewers"}}

# frob.lock holds the pins of packs and nothing else
[pack.acme]
version = "2.5.0"
digest  = "blake3:91ce..."
```
```text
$ frob check
design/model.grmb:343  DRIFT001  contract sibling_document changed (current 1.0.0 -> 1.1.0), its page did not: docs/design/shared/sibling-contract.md#3-the-document
                       edit the section in this ticket, or: frob ack docs/design/shared/sibling-contract.md#3-the-document --reason TEXT
$ frob stale
look   docs/design/shared/sibling-contract.md#3-the-document      1 item changed
yes    grant:process.spawn()                                      1 of 2: rev-a said yes; missing: a reviewer with another model
yes    accept:crates/frob/src/profile.rs::home:CAP001             nobody yet
yes    invariant:order.charged_once                               nobody yet: gone from design/shop.grmb. It still counts
no     config:check.tool.licences                                 rev-a, 24 Dec: "it now ends with 0 whatever it finds"
result: stale no looks=1 approvals=3 rejected=1 set=5c0e11ab
next: frob approve --reviewed-set 5c0e11ab --review
```

**Exact rules**

- `ack` is always one's own look and never a reviewer's yes. `approve` is always somebody else's yes.
  `--review` starts the listed reviewers and writes down their answers; `--reviewer N --verdict FILE` writes down an answer that somebody gave elsewhere.
  `reject SUBJECT --reason TEXT` is a no, by anybody. `approve SUBJECT --reason TEXT --review` asks again with a new reason after a no.
  `frob approve` takes the subjects of all three programs, `grimble approve` its own.
  `crunk approve` and `crunk reject` exist only for a repository without frob.
- **Where an answer stands.** A yes is a file in the change it belongs to and lands with it. A no is an event on every ticket that the change names (subject, fingerprint,
  claim, who, why): a try is overwritten all day, and a file there would be gone before the next reviewer reads it. A change without a ticket cannot get an answer; the
  message prints `frob work K --here`. The check before landing and the next reviewer's packet read these events.
  Without a ledger both are files, and a no that was deleted there is `E-REVIEW-GONE`.
- **Always events, yes and no alike:** answers to `page:`, `part:`, `game`, `law:`, `release:` and `ticket:K`. The first four are asked about something that has landed, so there is
  no change left that could carry a file. `release cut` reads them from the ledger; what a full run carries over by itself ([CK10](01-crunk.md#ck10)) `frob sync` writes there.
  A no to a picture or a text opens one repair ticket and holds up the release, nothing else.
- **The form of such an event** is one for all, kind `answer`: who, decision, claim, `because`, packet, commit, system, `carried`, `override`, the answers, and `about` with
  a subject and a fingerprint for each thing. Those about `page:`, `part:`, `game` and `law:` stand in `.events/answers/`, the others in the folder of their ticket.
  An answer counts while its fingerprint is the present one, for a picture question by question ([CK10](01-crunk.md#ck10)).
- **Answers about a ticket** (`ticket:K`: a criterion only a reviewer can judge, a removed one, a waiver) count as long as the ticket's changes are the ones that were read.
  A ticket can have several open questions, so each has its own entry in `about`: its kind (`judge`, `removed`, `waive`, `surface`, `duplicate`, `drop`, `list`), its words,
  its reason and the changes of the ticket. An answer covers the ones that stood in the packet and no later one.
  A no ends when the one who said it answers again, or when a listed reviewer who has seen it and a new reason says yes. To hold a ticket back for another one there is the link `blocks`.
- **Subjects:** `grant:PERMISSION(ARGS)`, `flow:A:VERB:B`, `accept:PLACE:RULE` (also for `exempt`), `config:KEY` (or a file), `rule:ID`, `pack:NAME` (`pack:own` for rows of the
  project's own pack), `vet:NAME@VERSION`, `config:reviewers`, `page:NAME.VIEW`, `part:NAME`, `game`, `baseline:TOOL.RULE.TICKET`, `ticket:K`, `release:VERSION:K`, `law:ID@LANG`, `doc:PATH`.
  From the model ([D61](03-language.md#d61)): the word of the item and its name, `claim:c1`, `goal:customer.buys`, `requirement:r_close`, `invariant:order.charged_once`,
  `entity:order`, `actor:clerk`, `node:api`, `policy:small`, `step:system.refunds`, `boundary:b_session`, `contract:order_v2`, `link:mail_job`, and `model:FILE` for a whole file.
  `vet:` also takes an action of a workflow, `vet:acme/deploy@9f2c1e7` ([D62](03-language.md#d62)).
- **How a place is written in them.** A box of a page is `PAGE.VIEW#BOX`, in every subject, baseline and list; inside its own page file the short name is enough.
  The rule begins after the last single colon, so `acme::TXN001` stays whole. As a key in TOML it is quoted: `[rules."acme::TXN001"]`.
- **A no holds for this state and this claim** and beats every yes. A changed state or a changed reason is a new question, and the next reviewer sees the no first.
- `ack` takes one thing per call. `approve` takes any number, or the whole list with `--reviewed-set D`, where D is what `stale` printed. `--all` goes.
- The reviewer must be listed on the base (`[reviewers.NAME]`, [FL31](#fl31)), must not be an author of the change, and is a person or an agent. No approval needs a person or a
  terminal. **What a yes proves:** that somebody was asked and what they read. One computer cannot prove who wrote a file; this stops whoever is careless, not a forger.
  Permissions that start processes, run code or reach any host need two agents with different models, or one person.
- **Nobody is listed:** nothing waits, whatever the subject, and a change that comes from GitHub (FL18) does not wait either. Every run prints how many exceptions nobody
  has reviewed, and `ticket show` and `release status` say `nobody has looked`. `frob init` writes no list, because on the first day nothing should wait;
  level 5 of [FL25](#fl25) asks for one.
- **One person is listed and nobody else:** the owner's ruling of 15 December holds. That person may agree to their own change with `frob approve SUBJECT --override-self REASON`.
  The answer says so, `status` counts it, the release lists it, and a second name on the list ends it.
- An approval file is named by its content, so two never conflict, and it lives as long as its thing. `frob.acks` has `merge=union`, and order means nothing in it.
  `frob.lock` merges normally: two updates of one pack must show as a conflict.
- **DRIFT001** needs no stored row: the item differs from the base, the text of its section does not, and no line in `frob.acks` names this item, this section and the new state.
  A section is its heading with everything below it: a change in 3.2 counts for a link to 3, a change in 3.3 does not count for a link to 3.2.
  A link is made only in the source (`documented_by`, `frob:doc`), never by `ack`.
- **A page of the tutorial needs somebody else's yes** (the owner's ruling: it is what agents learn from).
  It is asked for a page under `docs/tutorial/` and for `AGENTS.md` and `CLAUDE.md`, subject `doc:PATH`, when its text differs from the base, and when a command, a flag, a
  setting, a rule or a word of the
  languages that it names has changed its shape; the program finds these names in its code. Editing the page does not answer the second one.
  `frob ack` there is refused and prints the `approve` line.
- **A renamed node asks nothing.** A permission is old when the same node has it on the base, or when every file that the node owns now had it there under another name
  (a rename, a split). Otherwise it is new, and the question names the node: what `api` may do says nothing about `web`. A new `use POLICY` is the question `node:NAME`.
  For a flow, and for an `accept` on a node, `renamed_from OLD` is read.
  A place whose file or function is word for word one that is gone counts as the old place; for a function its own name may differ. So `refactor rename` rewrites no yes.
  Only a new place, a later end or a wider argument asks.
  With today's rule one rename asked 89 questions, 88 of them for nothing.
- One yes to a permission covers all places that this change adds for it, and the file lists them.
- Without a readable base everything is new and the run is Unresolved. **The full run asks for no looks and no yes**, because each ticket was compared with its own base.
  It lists landed commits that lack the mark "quick checks"; only these are compared, each with its own parent.
- In a repository without frob the files are called after its config file: `grimble.acks`, `grimble.reviews/`, `grimble-baseline.toml`, `grimble.lock` ([CK6](01-crunk.md#ck6)).
- Gone: DRIFT003, 005, 007, 008, AFFECT001, EXC005, the class `doc-doc`, `[link]`, all tables of single products in the lock, `--grants`, `--vet`, `--principals`,
  `--revoke` and the reviewer flags of `ack`.

---

<a id="fl22"></a>

## FL22. Old debt and exceptions

**Question.** The baseline names old findings by a sum over place and message. A function that was too long at 286 lines may grow to 400 today, and two dropped results may
become three. And in the code there are four words for "leave this": `accept`, `waive`, `defer`, `hotfix`.

**For keeping sums.** Short, exact. **Against.** They cannot say "worse". **For several words.** Each has its own case. **Against.** All are the same thing with another end.

**Decided: a line of old debt is `PLACE = N`, and N may only go down. In code as in the model there are two words: `accept`, which ends, and `exempt`, which says "does not
apply here, on purpose".**

```toml
# frob-baseline.toml
[grimble.LARGE001.M4V7Q2D]                     # program, rule or cause, ticket
because  = "functions between 250 and 400 lines from before the tighter limit"
findings = [
  "crates/grimble-bind/src/caps.rs::cap001 = 286 lines",        # the rule writes its unit. One entry per line, so that two tickets merge
]
[grimble.ERR002.7RW2K9D]
because  = "dropped results from before ERR002 knew std::fs::write"
findings = [
  "crates/frob-ledger/src/ops.rs = 2",                          # how many
]
```
```python
# frob:exempt LOG001 owner=payments because="stdout is the protocol the parent process reads"
def write_reply(reply): print(json.dumps(reply))

# frob:accept NEAT002 owner=payments until=2027-03-01 because="the bank's old interface wants six fields"
def charge(account, order, amount, currency, key, clock): ...
```
```text
crates/grimble-bind/src/caps.rs:4237   LARGE001  `cap001` is 330 lines long; 286 are allowed until M4V7Q2D is done
crates/frob-ledger/src/ops.rs:1611     ERR002    3 dropped results here, 2 are old (lines 1538, 1540, 1611; 1611 is from this change)
shop/pay.py:4                          EXC018    accept NEAT002 on `charge` is new, only its author has seen it:  frob approve accept:shop/pay.py::charge:NEAT002 --review
shop/old.py:1                          EXC013    exempt LOG001 covers nothing any more. Delete the line

$ frob ticket close M4V7Q2D
E-DONE-DEBT-LEFT  1 old finding of LARGE001 stands under M4V7Q2D.  Fix it, or hand it on:  frob ticket link M4V7Q2D <NEW> --kind superseded-by
```

**Exact rules**

- N is what a measuring rule reports as `value`, with its unit (`286 lines`, `14 calls`); otherwise the number of findings at that place. More is an Error with both numbers.
  (Without the unit all four readers of a test took `zx = 14` for a version.)
  For a picture the value is its fingerprint, `"page:basket.filled = b3:77e0"`: another picture there is a new finding, and the line goes with the first yes.
- **The first word of a table is the program that owns the rule,** as the rule's page says, not the one that ran it. Whoever runs a rule reads that table.
- **Without a ledger** the third part of the name is a word you choose, and the table has `owner` and `until` in place of a ticket. `accept` then needs `until=`, and `ticket=` is
  refused, because nobody can see whether the ticket is closed. `baseline adopt RULE --name WORD --owner WHO --until DAY --reason TEXT` writes such a table.
  The day lies at most 90 days ahead; after it the findings of that table are new again, and the message names the table. A later day needs a new yes.
  Such tables hold until their day also when a ledger comes later; `baseline adopt RULE --ticket K` takes one over. `grimble init` writes the packages of the first day into one,
  with the name from `--owner` and the day 90 days ahead, and says so.
- **`check` compares with the base, everywhere** ([FL31](#fl31)). Exit 1 means: this change brings something. What stands on the base as well stops nobody; the last line counts it as
  `on_base=800`, and `check --release` prints it. So a repository with 800 old findings is green on its first day at level 1. The baseline is for the release:
  `check --release` counts everything that has no line there and no exception. On the landing branch itself only what is not committed yet is compared.
  **A finding on a line that this change wrote is new**, also when the number does not rise. Only for a size or a time (`286 lines`, `40 ms`) the number alone decides, never for a count.
- **Who lowers it.** The last job of the quick checks does, from the lists of all jobs, in a commit of its own that holds nothing but this file; its mark stands on that commit.
  So a place that a ticket repaired is lowered when that ticket lands. A number goes down only where this ticket made it fall: the base shows the old number, the ticket's tree a lower
  one, in whatever file the repair was made, and the rule ran and could judge the place (never at `not_run`, `skipped`, `vacuous`, TOOL001 or `parse-error`). A line at zero goes.
  A number that falls because a rule changed, or because it no longer sees anything, is lowered by `--fix --only RULE`, typed by whoever changed the rule.
  At home `check` says how many lines can go down, and stops nothing.
- Only `baseline adopt` adds lines, only for findings that the rule or tool, as it is now, also reports on the code
  of the base, and only with a yes.
- The words of a message never count. The check before landing compares in the same way.
- After a merge with two lines for one place the lower number counts.
- **A revert.** The exact reverse of a landed commit (FL15) brings back what was there: nothing in it counts as new, and none of it asks for a yes. `frob land` writes back the
  lines that the landing had lowered, at most to what stood there before. **Moved code** keeps its number:
  `frob refactor` rewrites the place, and `check --fix` does it for a move by hand when the body is the same, the old place is gone and the sum is not higher.
- A closed ticket cannot own debt; `close` and `drop` are refused alike. The link `superseded-by` hands it on, to a ticket that nobody else holds, and the file is not
  edited. BASE002 follows the chain.
  The first time asks nobody. From the second time on it needs the yes for `baseline:TOOL.RULE.NEW`.
  `exceptions list` prints the day the debt was taken over and how many tickets have owned it.
- `accept` needs `owner=`, `because=` and one end: `until=` at most 90 days ahead, or `ticket=`. `exempt` needs `owner=` and `because=`; a rule can forbid it (EXC008).
  `owner=` is any name, a person or a team, and is compared with no list.
- Both stand directly above one item or statement and cover one finding there; `count=3` says three. One more is new, at its own line;
  one less is EXC013 with the number to write. No patterns, no `scope=`, no `exceptions.toml`. A folder is `exclude` in `[rules.ID]`;
  many old findings are the baseline.
- **A finding about a whole file** (too long, no owner) is covered by a line in the first comment of the file, on a page above its first heading.
  Such a line covers what names the file, never what stands inside it.
- On a page the line is a comment, `<!-- frob:accept DOC007 owner=docs until=2027-03-01 because="..." -->`, and above another heading it is for that section.
  In a style sheet it is `/* frob:accept SPACE001 owner=web until=2027-03-01 because="..." */`, above one declaration or one rule. All three programs read `frob:`.
- Covers nothing: EXC013. Past its day: EXC014. Ticket closed: EXC003. Hides a finding from us with the tool's own comment (`# noqa`): EXC017. New and not approved:
  EXC018. For an Unresolved the line names its cause in the place of the rule: `frob:accept unresolved-edge owner=...` ([D65](03-language.md#d65); without one EXC016).
- The approval belongs to the line, not to the code under it. A later change of the function asks nothing again, but a later end does, and so does a higher value under a
  measuring rule: a yes for 286 lines is none for 1,000.
- A file that cannot hold a comment gets `[[accept]] at = "FILE"` in `frob.toml`.
- There is no command that writes an exception. `frob explain FINGERPRINT` prints the finished line, the file and the place; five of five test agents put it right.
- `exceptions list` shows all exceptions and debts, by end: `accept`, `exempt`, `sorry`, `planned`, `assumed`, rules that are off, and the baseline.
- `waive`, `defer`, `hotfix` and `grimble:accept` go in one step, together with the 98 lines that use them.

---

<a id="fl23"></a>

## FL23. Commands: one word for one idea

**Question.** The three programs have 196 commands. Some ideas have three (`why`, `rule why`, `graph why`), some words mean two things (`ack` with and without a reviewer). Which stay?

**For few commands with many flags.** A short list is easy to read. **Against.** Permission lists and help work per command:
whoever may read must not get a writing flag along with it. The grammar of `verb-cohesion.md` holds.

**Decided: its grammar stays (one word for what all share, `noun verb` for the rest). Where two commands do the same, one goes. What people type first is caught and
answered with the right command.** The fate of every single command stands in [08-commands.md](08-commands.md).

| All three | frob | grimble | crunk |
|---|---|---|---|
| `init`, `check`, `fmt`, `explain`, `next`, `status`, `doctor`, `tutorial`, `trust`, `serve` | `work`, `land`, `sync`, `owner` | `vet`, `shrink` | `show`, `diff`, `render` |
| `config show/diff/sync`, `rule list` | `ticket ...`, `test ...` | `graph show`, `scenario show` | `tokens`, `import`, `export` |
| `baseline adopt`, `exceptions list` | `milestone ...`, `cycle ...`, `release ...`, `changelog ...` | `rule new/test`, `pack update` | `rule new/test` |
| frob and grimble: `ack`, `approve`, `reject`, `stale`, `symbol list/show`; crunk has `approve`, `reject` only where frob is not used | `mirror ...`, `refactor ...`, `agent ...`, `self update` | | |

```text
$ frob waive SHOP001
E-USAGE  there is no `waive`. An exception is one line in the code or the model, and `frob explain FINGERPRINT` prints it for you
$ frob callers charge
E-USAGE  there is no `callers`:  frob symbol show charge
$ frob ticket requeue K7Q2HM4
E-USAGE  there is no `ticket requeue`:  frob ticket release K7Q2HM4
```

**Exact rules**

- **A name goes in the change that brings its replacement, never before.** What has its replacement already changes in one commit per program, with help, tutorials, hooks and
  pages; every other command goes with the ticket named beside it in [08-commands.md](08-commands.md). No old name runs beside the new one.
  Each command has a list `guesses`: old and likely names, answered with exit 2 and the right line.
  **CI012** and the test of our own pages compare commands *and flags* in workflows, scripts, packaging and the texts of the hooks with the program.
- `check` takes `--only ID`, `--ticket K`, `--base REF`, `--release`, `--fix`, with it `--dry-run`, and `--timing`; frob and grimble also `--skip-tools`.
  It does the same everywhere and reads no `CI` variable. `--ticket K` looks at the files that differ between the base and the work tree.
  A second full check in one worktree waits for the first and says for which process and since when; after 9 minutes it gives up with exit 3. `--only` waits for nobody.
  The gates `local` and `ci` and the flag `--gate` go. A rule that stops only a release says so itself (`release_only`), and a plain `check` ends with "3 rules wait for `--release`".
- `explain` takes everything: a word, a rule, a code, a command, a place, a node, the fingerprint of a finding. Without a word it lists what it knows.
  `explain PLACE --rule ID` shows step by step why a rule fired or not. `why`, `rule why`, `rule words`, `graph why` and `policy why` go.
- For code there is `symbol list` and `symbol show`: where it is, who calls it, who tests it, where it is written about.
  A call the tool cannot decide is printed as `possible`. `explore`, `outline`, `map`, `xref` and `query` are not built.
- `frob sync` fetches and sends everything: tickets, claims, results. `remote`, `coord`, `lease` and `claim` go as commands.
  The hooks after a checkout and a merge call `frob sync --fetch-only --background`: it returns at once with 0, writes only the ledger and the cache, and does nothing in
  CI, during a rebase, or when the last fetch is still fresh. What went wrong stands in `doctor` and in the next `status`, with its day.
  The hook after a commit knows the ticket from the name of the branch, `try/K` or `try/K.2`. `frob sync` writes its own block in a hook anew when it differs from what this
  program would write. `pull` and `push` are answered with these two lines.
- The project's own rules are run and tested by the program that knows their words (D56): `grimble rule new|test`, and `crunk rule new|test` for what a picture shows.
  `rule check` is part of `rule test`, `rule fmt` of `fmt`, `rule fix` of `check --fix --only ID`.
- `migrate` exists nowhere. There are no users yet: a commit that changes a form brings the converted files. `frob ticket repair` mends the ledger, also to a new form.
- The tools for agents (`serve`) are made from the list of commands: each one that only reads is offered, with the same JSON and the same arguments, except those that write
  or start programs (`--fix`, tools from outside). The list of commands marks them, and the permissions that `init --agent` writes come from the same marks:
  `check` can write (`--fix`), so an agent reaches it through `serve`. A test compares the two. The three hand-written tools of grimble go.
- No command uses the network unless its help says so, and frob sends no messages: `[notify]` goes. Whoever wants one takes it from `--json` in a workflow.

---

<a id="fl24"></a>

## FL24. What a command answers

**Question.** An agent reads the last lines of a long output. What must stand there? And how do proposals, many changes at once, and old numbers work?

**For a form per command.** Each has its own story. **Against.** Hooks search for five different closing blocks today, and a count of 0 can mean "none" or "nobody looked".

**Decided: one last line of the same form everywhere, made from the same data as the JSON. A proposal is applied by its name. `status` never runs anything and says how old it is.**

```text
$ frob check
error[CAP001] shop/pay.py:40   net.connect to files.example: node api has no permission for it          7c19e2a4
error[DOC002] docs/pay.md:12   the heading is gone                                                      1b02c9d7
error[DOC002] docs/pay.md:31   the heading is gone                                                      5d7714be
error[DOC002] docs/refund.md:8 the heading is gone                                                      a90c3f12
  and 55 more of DOC002: frob check --only DOC002 -v
result: check no errors=59 unresolved=1 on_base=37 not_judged=296 rules=412
next: frob explain 7c19e2a4

$ frob status
checked   3fa91c2, 41 min ago, complete; 6 commits and 2 changed files since
then      2 errors, 1 unresolved; old findings: 37 under 4 tickets
result: status ok checked=3fa91c2 commits_since=6 errors=2 unresolved=1        # a fresh clone says: checked=never errors=unknown

$ grimble shrink
- node api  may fs.write(path="/var/cache/**")        no code uses it
result: shrink ok permissions=1 written=0
next: grimble shrink --apply-plan 9f3a1c07            # another agent lands a use of it meanwhile: E-PLAN-STALE, and the new proposal

$ cat pay.jsonl
{"verb":"ticket.new","as":"epic","args":{"type":"epic","title":"Pay by invoice"}}
{"verb":"ticket.new","as":"form","args":{"type":"task","title":"Invoice form","parent":"@epic","points":2,"acceptance":["the form sends an order"]}}
{"verb":"ticket.link","args":{"ticket":"@form","kind":"blocks","other":"K7Q2HM4"}}
$ frob ticket import pay.jsonl
result: ticket.import ok lines=3 epic=R8WQ41D form=T2N6KAF commit=1c77e0a     # the same file again: ok lines=3 already=3
```

**Exact rules**

- The last line is `result: COMMAND ok|no|refused|broken key=value ...`; after it at most one `next:`.
  ok is exit 0 and no is 1. Refused is 2 when something was typed wrong and 3 when what stands there does not allow it, each with its code. Broken is 4.
  The same object is the last key of the JSON.
  What could not run (`not_run=`), what somebody left out (`skipped=`), what no rule could judge (`not_judged=`) and what a release waits for (`owed=`) stand in it when they are not 0;
  what nobody measured is `unknown`, never 0. `check` says in the line before it whether what it found stops the ticket.
- **Text for everybody, JSON when asked.** A command prints the same text on a terminal, into a pipe and into a file; `--json` prints JSON.
  Today it switches to JSON because nobody seems to be looking, and `--text` switches back; both go.
  `-q` prints only the lines `result:` and `next:`, and a refusal still says why on the error stream.
  When the answer is itself a document (`--format md`, `--out -`, `changelog show`), the line `result:` goes to the error stream. Two commands talk to programs:
  `agent hook` prints only the reply that its caller expects and always ends with 0, and `sync --background` prints nothing.
- **`grimble status`** says for each node what it may do and what of that is new, wider, narrower or gone since the base.
  It reads the model at both places and is always fresh; what only the code can tell comes from the last report, with its commit and age, or stands as `checked=never`.
- More than 10 lines of one kind fold to 3 and the command that shows all. What this ticket brought is never folded. `--json` has everything.
- Five commands propose: `shrink`, `ticket plan`, `cycle plan`, `refactor move`, `refactor rename`. They write only with `--apply-plan ID`;
  ID is a sum over question, inputs and result. If something changed it is `E-PLAN-STALE`, and nothing is written. All others write at once and take `--dry-run`.
- `refactor` does not write into files with uncommitted changes (`E-PLAN-DIRTY`), never commits, and prints the `git restore` line. There is no `undo`.
  It asks for no claim and looks at no scope (`E-REFACTOR-NOT-LEASED` goes with the file leases, FL16).
- `ticket import FILE` (JSON lines, `-` for standard input): new, update, link, unlink, comment. All or nothing. `@name` is a ticket made earlier in the file.
  Each event keeps the sum of its line, and a line whose sum is known is `already`. A known alias with another text refuses the file; with `--from` (FL18) that line is passed over
  and named. `ticket update K --add-alias '#412'` ties an old issue to a ticket.
  The ledger is public. So a text with a home folder (as TICK004 finds it), an e-mail address or something that looks like a secret is refused, and the cleaned line is
  printed. `ticket new`, `update` and `comment` ask the same function.
- **One option says how an answer is written:** `--format text|json|md|mermaid`, and `--json` is short for `--format json`.
  A command lists the forms it has and refuses the others with that list. `check` also has `sarif`, the one form for other tools. `--prose` and `--mermaid` go.
  `scenario show --trace` stays, because it shows something else.
- `explain PLACE --json` gives `answers[]` with `kind`, `rule`, `verdict`, `because`, `place`, `next_command` in all programs, and ends with 0 also when something fires.
- `grimble vet update` fetches the list of known holes; with a folder it stays offline. The check is on wherever a lock file is, and no setting switches it. A list that is missing or
  older than 30 days is a check that did not run: `not_run=1(vet)`. `init --with ci` writes `grimble vet update` as a step; here the quick checks take the list that came with the
  pinned checker, so no builder waits.

---

<a id="fl25"></a>

## FL25. How far a repository goes along

**Question.** A repository can use a little of frob or all of it. Where does it start, who raises the level, and what does the highest one mean?

**For starting high in a new repository.** Nothing old is in the way. **Against.** An error on the first evening about a thing nobody chose drives people off.

**Decided: `frob init` writes level 0, `frob init --with ci` writes level 1. The level is one number in `frob.toml`, and `check` holds the repository to it.**

| Level | The repository promises | `check` looks for |
|---|---|---|
| 0 | nothing; it only looks | `frob.toml` can be read. `check` prints what it finds and ends well |
| 1 | nothing gets worse | a CI file of the repository (`.github/workflows/*`, `.gitlab-ci.yml`, or what `[ci]` names) runs `frob check` for every change |
| 2 | every change has a ticket | the branch `frob-tickets`, and a ticket in each commit that this change brings |
| 3 | the code has a model | the model loads and owns every top folder with code; `grimble check` is clean |
| 4 | what is promised is proved | no goal or scenario is only written down; dependencies are vetted |
| 5 | somebody else looks before a release | the three facts below |

```text
$ frob init --with ci
wrote frob.toml (frob_version, [adoption] level = 1, [ci] quick, full), .gitignore, .github/workflows/quick.yml and ci.yml for python, the block in AGENTS.md
$ git rm -q .github/workflows/quick.yml && frob check
error[LADDER001] level 1 promises that CI runs `frob check`, and no workflow does
  put it back:  git restore --source=HEAD --staged --worktree .github/workflows/quick.yml
  give it up:   level = 0 in frob.toml, then  frob approve config:adoption.level --review
$ frob next
1. 31 files have no linter (python)         ADOPT011
     do it:               add [[check.tool]] def = "ruff" to frob.toml
     quiet below 62:      [rules.ADOPT011] quiet_below = 62   with a `because`, in frob.toml
```

**Exact rules**

- `LADDER001` is the only id for a promise that does not hold. A lower number than on the base is a looser setting (FL19).
- That the branch *demands* the check, only the server knows. So it is a line in `frob next` and no part of level 1.
  So is a commit on the landing branch that names no ticket: it stops nobody's next change.
- **`init`** takes `--with ci|tickets|release|grimble|crunk` (several at once), `--branch NAME`, `--agent NAME`, `--fix`, `--remove-hooks` (all hooks of frob) and `--dry-run`.
  `--with ci` also writes the block in `AGENTS.md`, between two marks; `--with tickets` makes the branch and writes level 2.
  `--agent claude` writes `.claude/settings.json` with the server and the commands that only read, and
  the line `@AGENTS.md` into `CLAUDE.md`. `grimble init --with ci` and `crunk init --with ci` are for repositories without frob;
  where frob is used they answer with its line. `frob agent install --agent NAME` writes what stands in `[agent]` on the default branch, and without `frob trust` only
  frob's own hook lines; a difference is a line in `next`.
- **The names of another repository.** `[ci] quick, full, slow, build, publish` name its workflow files, and `[land] branch` names the branch that work lands on ([FL31](#fl31)).
  `build` tests and builds what will be published, `publish` uploads it. `init --with ci` writes the first two for the languages it finds, `init --with release` the last two with the
  files that this product ships. Where work lands on `main`, a release moves no branch (FL14).
- **`init` overwrites nothing.** Where a workflow of that name is there it writes `frob-quick.yml` or `frob-full.yml`, and `[ci]` names them. For a team's own workflow it prints the
  last job ([FL30](#fl30)) to paste. `quick` starts by hand and for every pull request, and `frob land` always starts a run of its own.
- **What a repository can do without them.** Without a `full` workflow (`full = ""`) the lists that `quick` uploads close its tickets;
  without any, `frob land` checks on this computer ([FL30](#fl30)).
  Without a ledger `release cut` asks for no tickets and no epics, only for the green run and an empty list of what is owed. What is missing is named with the file to write.
- Level 5 is three facts: the base lists a reviewer besides the owner; the next milestone says how strict it is (`[vmodel.release.milestones]`);
  there are no pages, or crunk's result is clean.
- A missing tool is never a finding, because which tool to use is taste. It is a hint like any other ([D54](03-language.md#d54)):
  one line in `next`, quiet with `quiet_below` and a reason until twice as many files lack such a tool. At most one tool per language and job is recommended.
- `ADOPT-CLAIM`, `ADOPT-REGRESS`, `TOOL003`, `baseline.file` and a command `level set` are not built. Without `[adoption]` the level is 0.

---

<a id="fl26"></a>

## FL26. Tickets from the model

**Question.** The model knows goals, scenarios and steps, and which of them are not built. Which tickets come out of it?

**For a plan in waves** (first contracts, then a skeleton, then the rest). Everybody knows where they are. **Against.** A wave waits for its slowest ticket.
The order is in the model already: a step waits for the shape it uses and for nothing else.

**Decided: one ticket for each thing the model still owes. A goal is an epic, a scenario a story, a step exactly one task. What waits for what is read from the model.**

```grmb
contract refund_row : Pii { shape planned "shop/models.py::Refund"; }
entity refund { in node db;  holds refund_row;  key refund_id;  only api writes;            // ties both steps to the shape
  states planned "shop/models.py::RefundState" { initial asked by system.asks_refund.ok;  asked -> paid by system.adds_credit.ok;
    asked -> stuck by system.adds_credit.account_gone;  final paid, stuck; } }
step system {                                                                               // writes_audit is built and tested
  asks_refund : { ok, wrong_state, forbidden } serialized per order within 300 ms { api planned "shop/refund.py::post";
    only clerk else forbidden enforced_by "shop/auth.py::is_clerk";  ok, wrong_state, forbidden verified_by sorry; }
  adds_credit : { ok, account_gone } idempotent per refund within 1 s { handler planned "shop/credit.py::add";
    ok, account_gone verified_by sorry; } }
scenario refund_by_hand satisfies clerk.refunds_by_hand fails only with { wrong_state, forbidden, account_gone } {
  clerk.presses_refund -> system.asks_refund => { wrong_state => end err(wrong_state);  forbidden => end err(forbidden);
    ok => system.adds_credit => { ok => system.writes_audit -> end ok verified_by sorry;  account_gone => end err(account_gone); } } }
scenario stolen_button blocks crook.takes_a_refund {
  clerk.presses_refund -> system.asks_refund => { forbidden => end ok verified_by sorry;  ok, wrong_state => end err(taken); } }
```
```text
$ frob ticket plan
epic   clerk.refunds_by_hand
  task   refund_row, refund   1 pt   shape and states exist       can start                      # two steps use them, one file: one task
  story  refund_by_hand              end ok                       waits for asks_refund, adds_credit
    task   asks_refund        3 pt   ok, wrong_state, forbidden   waits for refund_row           # one task, though two scenarios run it
    task   adds_credit        2 pt   ok, account_gone             waits for refund_row
  story  stolen_button        1 pt   forbidden => end ok          waits for asks_refund          # it runs a step of this goal
built, no ticket: system.writes_audit
result: ticket.plan ok tickets=6 can_start=1 written=0
next: frob ticket plan --apply-plan 41d7be90
```

**Exact rules**

- A thing owes something when it has a `planned` place, a `sorry`, or a `delivers` that the code does not show. A view that is drawn and not built owes its page;
  the document between the programs names it (small point 13).
- **Whoever changes what a built step does takes its proof away** and writes `verified_by sorry` again; that is how the plan sees the work.
  Whoever builds the thing writes the name of its test in place of `sorry` and takes `planned` out, in the same change.
- The open ticket that `implements` a thing owns its `planned` and `sorry`; nobody writes `ticket=` there.
  It is not doubled, and a second run creates nothing. `renamed_from` is followed, here and in the close.
- **What a step uses** is what the model ties to it: the K of `per K`, a flow that it names, and each entity whose state it moves, with the contract which that entity
  `holds`. Only the code would show more, and there is none yet. Where nothing ties two things, the plan claims no order and prints "order not known".
- A scenario that `blocks` a harm stands under the first goal whose scenario runs the same step.
- A shape, entity, boundary or flow that two or more planned steps use gets a small task of its own, one per file, because files decide who can work side by side.
  Nothing else is taken out in front.
- The criteria are read from the model each time somebody looks, never copied: one per outcome, one per `end` that has a `verified_by`, one per open question.
  A shape, an entity, a flow, a boundary and a view have one: the place is there and `planned` is gone; for a view also its `snapshot` in a full run.
  The same goes for actor and goal, in `work`, in the lists and at the close alike. So such a ticket lacks no field and can start.
  One is met when nothing there is `planned` or `sorry` and its test passed in a full run that holds the ticket.
- A criterion that the model of the base has and the model of the ticket has not is a removed criterion: it needs a reason and a yes from somebody else (FL17).
- **PM038:** `done` is refused while the thing still owes something, is gone from the model, or the model cannot be read.
- What belongs to no goal goes under the epic named with `--parent`; without it the command refuses and lists these things.
  Points are the number of outcomes owed, rounded up to the scale; a story with tasks below it gets none of its own.
  Files are the places the thing names and the model file, which everybody may change ([FL16](#fl16)). A story may start without others.
- The planner changes no model and no ticket that exists. A ticket that was dropped is printed as "dropped, still in the model".
- There is no flag and no word for waves, skeletons or contract tickets. PM037 goes: a release stops at every debt in its scope anyway (FL14).

---

<a id="fl27"></a>

## FL27. Planning

**Question.** `frob check` is red when fewer than four tickets are ready, when a milestone is full, when a ticket is old.
Milestones ask for exit criteria, epics for metrics. What of this helps?

**For planning rules.** An agent does what a check demands. **Against.** The queue was "too short" in the very week in which a milestone was nearly done.
12 of 14 releases went out with an open exit criterion, 8 of them with an override. A rule that is overridden each time teaches overriding.

**Decided: no plan can fail a check, only a ledger that says something false. True but unwelcome things are lines in `frob next`. A limit in time or size is a
criterion that only a measurement can close. A milestone is a version, a sentence and a list of epics.**

```text
$ frob next
1. start      SB05K03  3 pt  print the setup for the mirror                     1J6PKS1 (high) waits for it        frob work SB05K03
2. complete   F6ZD24X  2 pt  names no files, 22 tickets wait for it             frob ticket update F6ZD24X --add-touches "crates/frob-evidence/**"
3. take over  B6V1JKZ  no push for 3 days                                       frob work B6V1JKZ --steal --reason TEXT

$ frob status --view work
in progress 4                                                                                               # words on the right are computed
  K7Q2HM4  release after a crash        waits for a reviewer, 3 h     criterion 2 has no answer            frob approve ticket:K7Q2HM4 --review
  B6V1JKZ  nested calls                 red, 12 min                   lint: crates/grimble-bind/src/caps.rs:88
  R2N6CFT  doctor names the stale row   waits to land, 4 min
  T5R9ENC  release_all gets a new name  being built, 40 min
todo 1,549: 142 can start, 1,199 lack a field, 208 wait for another ticket

$ frob ticket new --type task --parent 71J4ADM --points 5 --touches "crates/frob-check/**" --title "frob check answers in 10 s when nothing changed" \
      --acceptance "frob check --skip-tools, second run: at most 10000 ms"
K7Q2HM4  todo.  Criterion 1 holds a number: only a measurement closes it. In the same change write the row of frob.toml
                [[budget]] command = "frob check --skip-tools"  budget_ms = 10000
$ frob ticket update K7Q2HM4 --add-label grimbel
E-TICKET-INPUT  no ticket has the label `grimbel`. Nearest: grimble (91).  Really new?  --new-label grimbel
```

**Exact rules**

- One planning rule stays in `check`: **PM002**, an epic is done while work under it is open. Three stand in the close and refuse it there, as PM038 does today:
  **PM038** (the thing still owes something), **PM039** (nothing of it was touched), **PM047** (its evidence is missing).
  One is asked at a release, from the lists of its commit: **PM051** (a critical test did not run).
- PM001, PM003 to PM014, PM020 to PM029, PM031 to PM037 and PM040 go, with `ready_min`, `strict`, `intangible_share`, `sprint_gate`, `flavour`, `[objective]` and
  `[pm.metrics]`. A `sorry` needs no ticket: `ticket plan` makes one, and a release stops at it anyway.
- **What PM026 did stays, inside the close:** a diff that changes what users touch, the **public surface**, needs a yes to `ticket:K`, whatever type and points say,
  and also when a test came with it. It is the stop against filing work small so that nobody has to look at it. The public surface is these four and nothing else:

  | | Read from |
  |---|---|
  | a route | the `key` of an `Entry` of the kind `api` ([D52](03-language.md#d52)) |
  | a command and its options | an `Entry` of the kind `cli` (argparse, click, typer, clap, commander) |
  | a variable from outside | the `key` of the `Effect` `env.read` |
  | a public signature | the `pub` items of a library crate; other languages are not read yet |

  What a program cannot read there asks nobody, and the ticket stands under "Landed without a line" ([FL32](#fl32)).
- **A limit that only a measurement can show** is a criterion that names a command and a limit in time or size. It is met when the slow lane has measured that command after
  the landing and the median is at most the number (for "at least": not below it). The spare room that the budget itself has does not count here.
  Budgets are rows of `frob.toml` in every repository, `[[budget]]` with `command` and `budget_ms` or `budget_bytes`; without a `slow` workflow the full run measures them.
  The same change lowers the row to the number, and raising it later is looser (FL19).
  Every other number ("at most 2 retries", "erased after 10 years") is shown by a test, like a sentence. Of 30 such criteria in open tickets two have a unit of time or size.
- Refusals stand where somebody writes: `cycle new` needs `--goal`; `cycle assign` refuses a ticket that cannot start, and more than fits needs a reason;
  `work` refuses a ticket that lacks a field.
- **"Can start" is one function** for `next`, `work --next`, `cycle plan`, `cycle assign` and all lists:
  in `todo`, every field that `[pm] ready_requires` names is there, and every blocker is met ([FL15](#fl15)).
  In the plan of a cycle a blocker in the same cycle counts as met. The close asks the same function, and so does `work K`: a missing field is refused with the command that adds it, a
  blocker that is not met with `E-TICKET-BLOCKED` and two lines, `frob work BLOCKER` and `frob ticket unlink K BLOCKER`. Files in common never refuse.
  `work K` never asks about the cycle: the ticket joins the running one, marked `added`.
- **One order:** what is critical; a due date that has passed or lies within the length of a cycle;
  priority (the higher one of its own and that of an open ticket that waits for it); how many open tickets wait for it; age.
  No rank, no dragging, no saved queries. "This one first" is `--priority high`.
- **Fields that go:** `class`, `assignee`, `reporter`, `persona`, `capability`, `outcome_text`, `flavour`, `claim_idle_days`. `due` stays.
  The 80 tickets that hold such a story get it as the first sentence of their text.
- **The part of the product** is computed from the files a ticket names: the nodes whose `owns` covers them; without a model, the first two folders.
  `component` and `area` go. 106 tickets carry `area:grimble`, and not one of them names a file there.
- Labels are free, but a label no ticket has yet needs `--new-label`. The tools know `good-first`, `no-story`, `standalone` and `release:VERSION`.
  `creates:`, `milestone:`, `area:` and `component:` are refused with the right command.
- A ticket made while working starts in `todo` when it has a criterion and a parent; one that `implements` a thing of the model has its criteria there.
  `triage` is for what comes from outside or is only reported.
  Check once with 100 open agent tickets: if more than a quarter should be dropped, look at this again.
- `milestone move EPIC VERSION`, `milestone update` and `milestone drop` each take a reason. `release status` counts done, dropped and open apart, and what the model owes.
  Exit criteria go; a sentence no count contains becomes a criterion of a ticket.
- `ticket accept`, `attach`, `body` and `component` are not built. A picture that shows a bug and a big log are evidence of the kind `file`; neither goes into git, and the
  test of the repair makes the picture again. The rest is a link in a comment.
- `FROB_TICKET_GATES` goes. Test repositories say `ready_requires = []`. A test lists every environment variable that decides something.

---

<a id="fl28"></a>

## FL28. What a test run proves

**Question.** The Windows tests run in three parts, a fourth list says which tests fail without the fix, tests vanish, and a proof can turn out to be none. How do these reach a ticket?

**Decided: one list per commit, system and purpose, uploaded by the job that ran, joined when it is read. `frob sync` writes the results into the ledger. Two sides argued
about the details only.**

```text
$ frob test show --commit 9c41d07
x86_64-linux      12,631 of 12,631   complete
x86_64-windows     8,306 of 12,460   part 3 of 3 is missing: this run closes nothing. The next full run covers it
before (linux)     3 tests on the tree without 3 fixes:   2 failed    1 passed: R2N6CFT's test does not notice the bug

$ frob ticket show W3C8KPD
landed as 0d2f6b1, tests green on 5e7a0d3. Stays open: 2 tests that 3fa91c2 had are gone
  frob-worktree::it cleanup::sweeps_old          now cleanup::sweeps_leftovers, same body, passed: nothing to do
  frob-worktree::it cleanup::purge_keeps_unsaved   no test has this body. Say why it is gone:
     frob ticket evidence waive W3C8KPD --test 'frob-worktree::it cleanup::purge_keeps_unsaved' --reason TEXT --review

$ frob status --view quality                                                                        # these numbers are made up
landed in the week of    code tickets    broke the full run    named as the cause of a bug within 30 days
14 December              512             4 of 512              7 of 512      final on 19 January
bugs of that time: 31, cause unknown: 9.    Red runs without a found cause: 1, counted for nobody
```

**Exact rules**

- **Parts.** Each partial list says how many parts there are, which it is, and how many tests the runner listed before it split.
  A system is complete when all parts are there and the numbers fit. The newest attempt of a part counts. Nobody starts a part again:
  the next full run holds all these tickets anyway. The same part missing in two finished runs in a row counts as a red run, with the owner and the deadline of FL7, rule 4.
- **Only a run on GitHub closes something.** A list counts when a job of the full run made it; its address stands in the record. What a computer at home ran shows as
  `passed here`. It counts only in a repository where no workflow tests the branch, and then the record says so.
- **Met** means: at least one system ran the test, and it passed on each that did. `skipped` proves nothing and stops nothing; it is shown.
  A test that was skipped everywhere is gone ([FL29](#fl29)).
  A criterion that names Linux, Windows or macOS needs the pass from there.
- **Verified** (in the model) means: passed in the newest commit with complete lists, and test, cited section and named code read the same now.
  Otherwise it is `bound`, and the view says why. A local run shows as "bound, passed here".
- **The proof of a bug** comes from the list `before`: the commit under test, with the changes of these bugs taken out except for their tests, built once.
  `fail` there and `pass` in the ordinary lists is the proof. The job runs beside the tests and never turns a run red.
  It asks for all bugs that landed since the last complete list `before`, so a run that broke off loses nothing. When that tree does not build, the tickets whose files the
  compiler names get their fix back and it is built once more; these, and a bug whose test this system does not run, fall back to the weaker proof.
  So does a test that fails there only because a name is missing that the repair brings (an import error, a missing attribute, `is not a function`); a crash inside the old code
  is a full proof. The ticket says which one it is, and `status --view quality` counts the weaker ones apart.
  Older bugs without a proof (210 today) are for the audit.
- **Vanished tests.** git says which ticket took the function away. The same body under a new name that passed is a rename, and nobody writes anything. Everything else
  needs a reason and a yes. This replaces the free line in FL9, rule 3. **A test that holds fewer assertions than on the base** is treated like one that is gone:
  taking out the one line that is in the way would otherwise be less work than the honest way.
- **This is counted for the ticket as a whole:** an assertion that moved to another test is not missing (of 97 tests that lost assertions, 62 lost them in commits whose total
  did not fall). What an assertion is says one function (`crates/grimble-bind/src/assertions.rs`), and a helper that asserts counts as one.
  When the code under test went in the same ticket, one waiver takes them together: `--test 'cleanup::*'`, one reason, one yes.
- **Audit.** The slow lane repeats 5 proofs of bugs and tries 5 old bugs that have none. Which five follows from the number of the run, so all have their turn and nothing is
  stored about it. A repeated proof that no longer holds opens its criterion again and makes one repair ticket. An old bug whose test fails without the repair has its proof from then
  on; one whose test passes there is only printed. Tests of other tickets are not repeated, because every full run does that. Every output says "5 of 14 repeated".
  Five is fixed; what was built on 25 December as a weekly workflow with a setting of its own becomes this. No ticket that comes from here holds up a release.
  An opening that was wrong is taken back with a reason and a yes to `ticket:K`, and the old proof counts again.
- **Quality** is counted, not rated: which tickets broke the full run, and which a bug names as its cause within 30 days of landing. `ticket new --type bug` asks for
  `--caused-by K` or `--caused-by unknown`, and the number of unknown ones stands beside it. A commit is taken too and turned into its ticket.
  (How many tickets are opened again says nothing:
  that happened once in 3,643 closings, because faults found later become new tickets.) Counts, no percent below 100 tickets.
  A red run without a found cause stands apart, and a bug that frob opened for a red run counts only in the first column. The same view counts how tickets closed:
  on a test, on their landing, on a yes, on a waiver. No rule and no setting judges these
  shares (PM052 and PM053 go), because a landing is enough only for what needs no test, and every waiver has its yes ([FL29](#fl29)).

---

<a id="fl29"></a>

## FL29. What shows that a ticket is done

**Question.** The full run has passed 12,631 tests. Which of them show what this ticket promised? Who types that, and what happens when no test can show it?

**For typing it.** Whoever types the name of a test reads the sentence of the ticket once more.
**Against.** It goes wrong or does not happen. 138 of 2,575 such records name a test that is gone, one offers 1,902 tests for a single sentence,
and of 446 tickets that have landed and stay open 412 were refused because a record was missing.
Two ways around make it worse. `--no-evidence` was used 675 times, 644 times only to say "it has landed", which git knows.
Evidence by a command was used 1,040 times and never counted for more than a landing; all 28 of this December are `git merge-base`.

**Decided: git says which tests came with a ticket. A person says something only where a ticket has several criteria, or where no test can show it. The two ways around go.**

| The ticket needs (FL6) | What shows it | Who does something |
|---|---|---|
| landed: documentation, chores, small tasks | a commit on `dev-next` that changes something for it | nobody |
| a test, and it has one criterion or none | the tests that its own commits added or changed: all passed in a complete full run | nobody |
| a test, several criteria | the same tests, one line for each criterion. `ticket show` prints the lines | the builder, once |
| a test, for a thing in the model | the `verified_by` of that thing (FL26) | nobody, it stands there |
| an epic | every ticket below it is closed, at least one of them as done, and each criterion of its own is shown like that of any ticket. The commits of an epic are those of the tickets below it | nobody, or whoever shows the criterion |
| a reviewer | a yes to `ticket:K` | a listed reviewer |
| something no test can show | a waiver with a reason, and the yes to it | builder and reviewer |

```text
$ frob ticket show K7Q2HM4
landed as 4b1e90c.  Stays open: 1 of 3 criteria is not shown, and 1 test runs nowhere
  [x] "refunds once"                     refund::refunds_once    came with 4b1e90c, passed on 5e7a0d3 (Linux, Windows)
  [x] "at most 2 retries"                refund::retries_twice   named by fix-3, passed on 5e7a0d3
  [ ] "the mail survives a power cut"    nothing shows it. This test came with your commits as well:
        frob ticket evidence add K7Q2HM4 --test 'refund::mail_is_sent_again' --accepts 3
      no test can show it:
        frob ticket evidence waive K7Q2HM4 --accepts 3 --reason TEXT --review
  shop-web::cart keeps_the_basket        skipped on Linux, on Windows and in the slow lane since your commit 0d2f6b1
      let it run again, or say why it may go:  --test 'shop-web::cart keeps_the_basket'

$ frob land K7Q2HM4 --no-evidence
E-USAGE  there is no --no-evidence. Landing asks for no record; closing does:  frob ticket show K7Q2HM4

$ frob stale
yes    ticket:K7Q2HM4      may it close although nobody tests "the mail survives a power cut"?  its reason: "no runner can cut the power"
```

**Exact rules**

- **A landing** changes more than blank lines and generated files, and for a task more than comments. The empty commit of a claim is none.
- **Which tests came with a ticket.** Git compares the tests before and after its commits, by module path, name and body (280 of 13,018 tests share the last part of their name).
  *Added*: no test had this body before. *Changed*: the body differs in more than comments and blank lines. Another name, file or mark changes nothing.
  A commit that names several tickets is a landing of each, but its tests count only where the mark `frob:ticket K` above a test or a typed line says so; the lander treats
  these tickets as one. The ticket of the try may close on that landing alone (first row); the others need such a test, or a yes to `ticket:K`.
  The mark alone proves nothing: of 1,237 tests that commits of a single ticket brought, 757 carry no mark and 35 the mark of another ticket.
- **A new expected value shows nothing by itself.** When a ticket only replaces what a test expects (the text of an assertion, a snapshot, a file of data), the test now says what the
  code does, right or wrong. Then it needs an assertion more that reaches a changed line, or a yes to `ticket:K` with the old and the new value side by side.
  (35 of 591 tickets that changed code since 10 December did only that.)
- **None or one criterion:** met when there is such a test and all of them passed in a full run with complete lists that holds the landing. Without a criterion the title is
  the criterion, and `--accepts` is left out.
  The record names commit, run and tests. For a bug, an incident or a security ticket one of them also has to fail without the fix (FL10), and the record says which.
  If git finds none, the builder names one. A changed file that a test reads counts for that test. A test that came with the ticket, or that its criterion names, and that was red in a
  full run before the landing and green after it, is such a proof as well.
- **Several criteria:** `frob ticket evidence add K --test NAME --accepts N`, or `verified_by` in the model. No run is needed: the criterion waits for the next full run.
  A name that is neither in the code nor in the newest list is refused, with the nearest one; so is a test that neither came with the ticket nor reaches what it changed
  (`E-EVIDENCE-UNRELATED`). One test may show two criteria, and at most 50 may show one, as configured today.
  A newer line for a criterion takes the place of the older one. That needs a yes only when the test of the older one failed or is gone.
- **A test that ran on no system is gone.** Judged from the complete lists of all systems and the slow lane; comments are never read.
  The ticket whose commit switched it off stays open until it runs again or a waiver has its yes. So it is for a single system too, when the test ran there on the base.
  A test that has always belonged to one system is only shown (161 of 12,833 here). While a list is missing nobody owes anything.
- **`frob:todo K2`** above a test helps only when the test has never passed on the base: it waits for code that is not there yet (small point 7).
  K2 is another ticket that nobody else holds. It is open, and it can neither close nor be dropped while the test is off.
- **Leaving early.** A test that returns before it has asserted anything counts as passed, and 268 do that today. It is allowed only through one shared helper, `skip(reason)`,
  which fails when CI sets its variable, as `CRUNK_REQUIRE_PLAYWRIGHT` does already. A new `return` before the first assertion counts like a missing assertion (FL28).
- **A waiver** is always for one thing: a criterion (`--accepts N`), the proof of a bug (`--scope regression`) or a test that is gone (`--test NAME`, or a pattern when the code
  under test went too). It needs a yes to `ticket:K`. The question shows that thing and the reason; another reason is a new question.
  A limit in time or size (FL27) is never waived. The setting `waiver_review` goes, because every waiver needs a yes.
- **A file that somebody saw** (a log from the machine, notes of an observation) shows a criterion only together with a listed reviewer:
  `frob ticket evidence add K --file PATH --accepts N`, a yes to `ticket:K` with the file in the packet, and a build named in it that holds K's landing
  ([CK11](01-crunk.md#ck11)). Any other file that git tracks is refused, because the landing shows it. The rest is material:
  it needs `--note TEXT`, shows nothing, and stays in this clone until K closes; the ledger keeps its name, size, digest and note.
- **`--no-evidence` goes** from `land` and from `ticket close`. What was done by hand outside of the repository is judged by a listed reviewer.
- **A duplicate** closes with `frob ticket close K --duplicate-of K2`. K2 is open or done, and what waited for K waits for K2.
  A written criterion of K that K2 does not have in the same words counts as removed and needs the yes to `ticket:K`. A title does not count.
- **Evidence by a command goes**, with `allowed_tools`, `report_fields` and about 365 lines of lists of flags. What takes its place:

  | The command was meant to show | Now |
  |---|---|
  | tests pass (824 of 1,040) | the full run; for a runner frob does not know `frob test record --junit FILE` |
  | the old name is gone | a rule in `rules/` with two examples. It still holds tomorrow |
  | a number | a time or size budget in the slow lane (FL27) |
  | a linter is clean | `[[check.tool]]` (FL20) |
  | it has landed | git |
  | a fact of one day | the yes of a reviewer |

  Records that exist stay readable and count as a landing, as today.
- **Tickets that landed before all this** go through the same door. Of the 446, 47 need only the landing and 187 are shown by the tests they brought: the first complete full run closes them
  (for these old bugs it is enough that the test came with the repair; the audit of FL28 tries five of them in each slow run).
  About 212 are left: 193 whose sentence needs a reader, 19 without any test. They are closed once, by one list and one yes.
  `frob ticket repair --close-list FILE --ticket K` writes the list as a comment on K, the yes to `ticket:K` is for exactly this list, and the same command then closes
  exactly these; with another list it is `E-CLOSE-LIST-CHANGED`. Each closed ticket keeps which ticket and which answer closed it.
  The option takes only tickets that landed before the commit that switches this decision on, and goes with the next release.
  The reviewer reads the list and checks 20 of it, drawn by lot, against the code. More than one wrong, and the list goes back.
  A closed one says "closed on its landing, never measured (clean-up)", and the quality view counts these apart. What was reverted, or is mostly gone from the code, stays open.
  `ticket backfill` goes.
- **Look again** when more than 5 of 50 closed chores changed what the program does (then `chore` has become the way around),
  or when in 50 tickets the tests that git names do not fit the sentence more often than those that somebody typed.

---

<a id="fl30"></a>

## FL30. Landing, step by step

**Question.** FL4 to FL7 say what a landing has to do. But who starts the checks of a try, what says that its work is finished, what if two agents land at once,
and who takes a broken ticket back when its author is gone?

**For one program that stays** (as today: a lock for the whole landing, a queue in a file, a watchdog). It knows everything from the first step to the last.
**Against.** An agent's command is cut off after ten minutes, a computer goes to sleep, and a second lander knows nothing of the first. What happened stands on GitHub anyway.

**Decided: `frob land` remembers nothing. Each call looks at branches, marks and runs, takes the next step and returns. Whoever types it next goes on, on any computer.
`frob land K` is also how one says "K is finished": before that nobody takes it along.**

```text
$ frob land K7Q2HM4                                             # its builder, 18:05
sent       try/K7Q2HM4 at a77c1d9, quick checks started
result: land no state=checking run=5188
next: frob land K7Q2HM4 --wait 9m
$ frob land K7Q2HM4 --wait 9m
18:14      quick checks green. Three more are green: M3D8WXA T5R9ENC B6V1JKZ. batch/3fa91c2b.1 holds all four, checks started
result: land no state=in-batch run=5191 batch=3fa91c2b.1        # the nine minutes are over. The builder may go: anybody's next call goes on
next: frob land K7Q2HM4 --wait 9m

$ frob land --wait 9m                                           # another agent on another computer, 18:20. Nothing is started twice
18:24      red    crates/frob-worktree/src/cleanup.rs:88 cannot find `release_all`. T5R9ENC changed that file and leaves the batch
           batch/3fa91c2b.2 holds the other three, checks started
18:29      ...
$ frob land
18:53      batch/3fa91c2b.2 is green. dev-next -> 9c41d07, three tries deleted
result: land ok landed=K7Q2HM4,M3D8WXA,B6V1JKZ left=T5R9ENC untested=7 limit=24

$ frob land                                                     # 19:31
RED        run 5190 on 9c41d07: frob-lease::it expiry::clock_moves_back, only on Windows. First red at M3D8WXA
           repair by 19:54, or the next landing takes M3D8WXA back:   frob work M3D8WXA        # a new claim on the newest dev-next
$ frob land                                                     # 19:58, by whoever happens to land next. No repair is under check
           30 minutes are over. batch/9c41d07e.1 holds the revert of M3D8WXA and nothing else, checks started
```

What one call does, from the top; it ends after the first line that fits, except for the second and the third:

| It finds | It does |
|---|---|
| `land K`, and something of K is not sent, or no quick checks of its newest commit are queued, running or over | sends it and starts them |
| a newer commit with the mark "all tests" | moves the branch in `[land] tested_branch` to it, never with force |
| a red full run, and nothing that answers it has landed or is under check | names the ticket and the time. After 30 minutes the next batch is the revert |
| a stop ([FL7](../throughput-2026-12/01-design.md#fl7), rules 5 and 6) | `E-LAND-WAITS limit`, `repair-failed`, `revert-failed` or `repair-running`. Only repairs, reverts and the tickets of a patch go on, first and alone |
| a batch on this tip, its checks still running | says so. Nothing else lands meanwhile, not even a single green try, or no batch would ever end |
| ... whose run is missing or was cancelled | starts it |
| ... green | moves the landing branch and deletes the tries it took, in one atomic push |
| ... red, and the error names a file | the ticket that changed it leaves; the next round holds the others. When none or two of them changed it: FL4, rule 3 |
| ... red, and no file is named, or a check did not run | starts the run once more. The second time the answer is `broken`, and no ticket leaves |
| no batch, and one green try that stands on the tip | lands it as it is |
| no batch, and several, or one that does not stand on the tip | builds one: a repair first and alone, then `critical`, then what turned green first; at most 8 |

**Exact rules**

- **Finished** is what the holder says with `frob land K`. `frob sync` never starts a check. A try whose newest commit has no quick checks is unfinished and joins no batch;
  a new commit takes it out again until the next `frob land K`. `frob next` shows green tries that nobody lands.
- A batch is called `batch/<first 8 of the tip>.<round>` and is pushed only if that branch does not exist. So of two landers one builds it and the other goes on with it.
  A batch on an old tip whose checks have ended is deleted by the next call.
- A ticket that leaves a batch gets the mark `batch` = failure on its newest commit, with the run. It joins none before it has a new commit. Without that mark the next
  call would take it along again, because alone it is green. A try that does not apply on the others leaves in the same way, outside of `[land] shared_files`: the mark names the file and
  the other ticket, and the answer prints `git rebase origin/dev-next`. The single checks of FL4, rule 3, run on `batch/<tip>.<round>.<HANDLE>`.
- A green try that still owes its line for users ([FL32](#fl32)) joins no batch and holds up nobody else's call.
  Its own answer is `state=waiting`, and `frob next` shows its holder the two lines.
- `frob land A B` does the first line of the table for each of them, and says ok when all have landed. When the checks of K itself are red, `frob land K` prints their errors.
- `ok` only when everything asked for has landed. Else the answer is `no`, with `state=checking`, `red`, `waiting`, `in-batch` or `stopped`, and the line to type next.
- `--wait 9m` keeps the call open until there is something to do for whoever typed it, at most that long. `release cut` and `test fetch` have it too. The local lock holds
  only while a call writes. `--train`, `[land] train`, the queue files and the watchdog go.
- **What a run says.** Each job writes how its steps ended into a small file beside its lists (FL28), also when it is red. Each workflow that `[ci]` names ends with a job that starts
  nothing of the tested commit, runs also after a red one (`if: ${{ !cancelled() }}`) and reads only these files. It uploads `result-<attempt>.json`, kept 90 days, and then sets the
  mark with the address of this file:

  ```json
  { "form": 1, "by": "0.534.0+8e01f22", "commit": "9c41d07", "attempt": 1,
    "parts": { "linux": "ok", "windows-1": "ok", "windows-2": "failed", "docs": "ok" },
    "failed": [{ "test": "frob-lease::it expiry::clock_moves_back", "on": ["windows"] }],
    "new": [{ "file": "crates/frob-worktree/src/cleanup.rs", "line": 88, "rule": "rustc", "text": "cannot find `release_all`" }],
    "flaky": [], "hung": [], "not_run": [] }
  ```

  A part is ok, failed, skipped or missing. Tests are judged by their lists (pass, fail, skip or timeout, with the milliseconds), other steps by how they ended.
  The lander, the close, the release and `frob test fetch` read this file and nothing else; GitHub's own
  "success" only says that a run is over. The newest attempt decides, and what failed in an older one is listed as flaky.
  `quick` answers for the landing, `full` for "tested", `build` for the release. Without a `full` workflow `quick` answers for both.
- **The pinned program writes the file,** so a workflow may use only options which that program knows. A change that needs a new option lands in two steps, with a green full run
  between them. CI012, run by the pinned checker, stops the second step while the first is not tested.
- **After 90 days** GitHub deletes the files. The mark still says how the run ended, and whoever needs the lists starts a full run first. A deleted file is no red run.
- **Is the base red?** The full runs are read from the tip down to the last green one. Queued, running, cancelled or deleted: says nothing. Over and unreadable: a run with
  all its parts missing (FL28), so not green, and no stop of its own. This holds for the branch in `[land] branch`, also when that is `main`, and never for `release/X.Y`.
- **A repair** is known without a word for it: the ticket that broke the run, taken up again; a bug with `--caused-by` that ticket, when it is closed; or the ticket that
  `frob land` opens when no cause was found. Its quick checks also start what failed there, tests and other steps, on the same system, twice
  on the tip and twice on the try. One failure on the tip is enough, and one pass on the try. What passes twice on the tip was flaky, and nothing needs repair.
  Once a repair or a revert has landed, the first full run that holds it is the judge. When its own checks end red, the 30 minutes start anew.
  If no machine can run it because the workflow or `[land] untested_max` is the fault, a ticket that changes only that, with its yes, is the repair.
- No cause found: nothing is taken back, and the 24 go on counting.
- **Every ticket that frob opens for a repair looks the same.** Found by a test or a rule it is a `bug` with the criterion `TEST passes` or `RULE finds nothing at PLACE`; found by
  somebody's no it is a `task` with `SUBJECT has a yes`. Priority high, or critical while landing waits for it; due in 72 hours; 2 points; the parent of the ticket that brought the
  fault, or the label `standalone`; and the link `caused-by`. The event that makes it says who opened it, `opened_by`: `full-run`, `slow-lane` and `page` (a no to a picture or a text)
  hold up the release; `review` (a no to a ticket), `audit`, `checker` and `blind-rule` do not.
- **A test that hangs.** Whoever needed less than half of its time limit on the last tested commit and now runs into the limit twice has failed, like any other test.
  Only one that was slow before "did not run" (FL7, rule 2): it stands under `hung`, and the run is not red for it.
- **Other repositories.** With `quick` alone the same steps hold, and its lists close the tickets. Without a workflow, or on another host than GitHub, there are no marks. There
  `frob land K` says that K is finished and does the rest in the same call: it puts the batch together in a worktree of its own, runs `frob check` and `frob test run` there, pushes and
  says `checked on this computer`. What has passed for this very tree is not run again, and plain `frob land` has nothing to do and says so. The limit and the rules on repairs are off.
  Without a remote it moves the local branch. Where nobody may push to the branch, it opens one pull request per batch, and the next call looks whether it was merged.
- **Coverage** (COV004) speaks only at a release, and only about folders with a row `[[rules.COV004.threshold]]`. Below the row's number is an Error; a report that is missing is
  owed. The slow lane measures on the newest tested commit (`frob test run --all --coverage`), the run on `release/X.Y` its own commit, and only that one decides. In between
  `frob next` names what fell below. Without a row nobody measures, and nothing is owed.
- Gone: `require_base_green`, `block_branches`, `ci_required`, `ci_ignore`, `--override-base-ci`, `--no-land`, `E-LAND-BASE-RED`, `E-LAND-BASE-CI-UNKNOWN`,
  `E-LAND-BASE-CI-INFRA`, `[coverage]`.

---

<a id="fl31"></a>

## FL31. What stands in `frob.toml`

**Question.** There are 225 settings. FL19 asks somebody when one of them gets looser, and nobody has said which way that is. What is compared, what may stand unsaid,
and where does the wish of a single computer go?

**For a setting for every taste.** Each one was wanted once. **Against.** Most of them only make a check quieter or keep an old way alive, and each is a question on the first day.
The file of this repository has 716 lines, and 303 of them are one list of names for one rule.

**Decided: 74 stay, 42 move under the rule or table that reads them, 109 go. Each says in the code which way is looser, by what it decides, not by who reads it.
What decides something stands written out in the file, as the owner ruled. What only one computer feels stands outside of the repository.**

```toml
# frob.toml of the shop on level 5. `frob init` wrote the lines that have a default, somebody the others.
# Shortened: the values of all rules that ship stand here too, about 40 lines of the form of LARGE001 below
frob_version = "0.534.0"                      # this version judges (FL33)
[adoption]
level = 5
[ci]                                          # files of .github/workflows, "" where there is none; the last line says something else
quick = "quick.yml"
full = "ci.yml"
slow = ""                                     # so the full run also measures the budgets
build = "build.yml"
publish = "publish.yml"
needs_review = ["tools/run_tests.py"]         # this file could blind the tests (FL19)
[land]
branch = "main"
tested_branch = ""                            # a second branch that follows what is tested; here none
untested_max = 24                             # 0 would mean: nothing lands while anything is untested
shared_files = ["design/shop.grmb"]
[check]
exclude = ["vendor/**"]
max_file_bytes = 1048576
[[check.tool]]
def = "ruff"
[[check.tool]]
def = "tsc"
dir = "web"                                   # so two rows may start the same tool
args = ["-p", "."]                            # the planted mistake runs with them too: arguments that blind a tool are TOOL001
[reviewers.mira]                              # a person
emails = ["mira@shop.example"]
[reviewers.rev-a]                             # an agent
model = "model-a"
command = ["review-agent", "--model", "{model}", "--json"]
[reviewers.rev-b]
model = "model-b"
command = ["review-agent", "--model", "{model}", "--json"]
[[budget]]                                    # measured, never estimated (FL27)
command = "shop report --month 2026-11"
budget_ms = 4000
[changelog]
required_when_changed = ["public-surface", "web/src/pages/**"]      # then users can notice something (FL32)
[pm.evidence]
landed_max_points = 2
regression_types = ["bug", "incident", "security"]
regression = "fails-before"                   # from strict to loose: fails-before, added, off
[rules.LARGE001]
max_lines = 250
[rules.LOG001]
modules = ["shop/log.py"]                     # added to the names that ship with the rule
[rules.SEC131]
quiet_below = 14
because = "all of them compare with a constant of ours"
[[tables.layer]]                              # rows of a rule of our own (D56)
name = "web"
files = "shop/web/**"
may_import = ["shop.web", "shop.api"]
[[tables.forbidden_import]]                   # rows of a rule that ships, INV002
package = "requests"
files = ["**"]
except = ["shop/http/**"]
because = "shop/http sets the time limits"
[packs.acme]
from = "https://git.example.com/acme/rules"
paths = ["billing/**"]
[market]
countries = ["DE"]
buyers = "consumers"
run_by = "company"
renews = false
shares_data = false
[crunk]
shots_on = "ubuntu-24.04"
[crunk.export]
css = "web/gen/tokens.css"
[vmodel.release.milestones]
"2.4" = { tiers = ["v2"], roots = ["customer"] }
```
```toml
# .git/frob/local.toml: the same form, for this clone and all its worktrees. Never sent, never read on GitHub
[worktree]
target_slots = 3
[tests]
unity_editor = "D:/Unity/6000.1/Editor/Unity.exe"
```
```text
$ frob config diff --base origin/main
check.max_file_bytes    1048576 -> 65536      looser: files above it are not read           config:check.max_file_bytes needs a yes
check.tool.tsc@web      new                   stricter                                      judges now
rules.LARGE001          max_lines 250 -> 0    refused: a number never means "off". Write  enabled = false  with a `because`, and that needs a yes
```

**Exact rules**

- **Which way is looser.** `free` is only what changes lists, hints, speed or layout. Every other setting has a direction, whoever reads it: `more`, `less`, `added`, `removed`,
  `any`, or its words from strict to loose. `[agent] items` and `hooks` start programs on everybody's computer: `any`. The list for all of them stands in
  [08-commands.md](08-commands.md#settings). A number that several rules read is looser as soon as one of them finds less.
- **The values are compared, not the text:** the file of the base as the program of the base reads it, with the file of the ticket as the program of the ticket reads it.
  So order and comments mean nothing, and a new version whose default is looser shows up as a change like any other (both programs print `config show --json`, and that is compared).
  Compared is what the ticket changed against the place where it started. Until a looser value has its yes the value of the base judges, at home too; a batch is judged by the merged file.
- **A ticket that brings a setting to the program, or takes one out,** runs both programs, and each judges both trees with the one settings file it knows.
- **No invisible settings** (the owner's ruling of 2 October stays): `frob init` writes every setting that has a direction, with its value, also when that value is "none"
  (`full = ""`, `tested_branch = ""`), and `config sync` adds those that a new version brings. One that is missing is CFG001, an Error of `check`.
  A `free` one stands there only when somebody changed it. `config show` prints every value and where it comes from.
- **No value means "off".** `0` and `[]` are taken at their word; where a rule makes no sense with them the file does not load. Off is `enabled = false` at the rule, and that asks.
  A list adds to what ships, so in a list that allows, `[]` means nobody beyond it.
- **A number stands under the rule it was made for,** also when others read it; the pages of the others and every message name that address. It holds when that rule is off.
- **Rows have a name.** Each `[[table]]` says in the code which of its keys is the name: `def` with `dir`, `scope`, place with rule. The same name twice does not load, the order
  means nothing, and the subject of a yes is `config:check.tool.tsc@web`.
- **One computer or one person:** `frob/local.toml` in git's folder of the clone, or in the user's own settings folder. Only `free` settings, paths of programs, the name one acts
  under and `[sync] remote` may stand there; one with a direction is refused with that reason.
- **Where work lands** says `[land] branch`: a plain name, read by all three programs, direction `any`. It is read from the default branch of `origin`, so no ticket can choose its own
  base, and the branch it names has to name itself too (`E-LAND-BASE-REDIRECT`). While the default branch says nothing about it, the file at hand counts, and every command says so in one
  line. Without a remote it is the local branch of that name, and `land` moves it (FL30). `init` writes the default branch of `origin`, or the one that is checked out, and prints it;
  `--branch NAME` names another. When no branch has that name, `check` says "no base, everything counts as new", and `work` and `land` stop with `E-LAND-NO-BRANCH`.
  `--base` in a workflow wins. Nothing guesses any more.
- **Reviewers.** `[reviewers.NAME]` has `emails` (a person) or `model` (an agent), and then maybe `command`, with `{model}` in it, and `timeout_secs`. Two agents differ when their
  `model` differs. An agent with a `command` answers only through `--review`; `--verdict FILE` is for one without, and its answer says `by hand`.
  A session of an agent never answers as a person, whatever address git has there: `E-APPROVE-AGENT`. The subject of a change is `config:reviewers`.
  This is the one list of `config-consolidation.md` 4.8 under a shorter name; the `[review]` table, the two lists in `[evidence]`, tiers and assurance go.
- **An unknown or old key stops `check` and nothing else** (`E-CONFIG`). Every other command says so in one line and goes on, so nobody loses the tickets because of a file that is
  newer than their program. The message names the new place, from the list that also makes page 08.
- **The day it changes.** The 42 moves come in one commit, because each of them makes the file unreadable for the pinned checker. A setting that goes does so with the ticket that
  takes its feature away. Whenever the pinned checker cannot read a tree's settings, that quick run builds the checker from the tree, as for a changed rule (FL19).
- `config sync` is a command of all three programs, and `upgrade` is answered with it.
- **Units** are the last part of a name: `_ms`, `_secs`, `_hours`, `_days`, `_bytes`, `_mb`.

---

<a id="fl32"></a>

## FL32. The line for users

**Question.** REL003 asks nearly every ticket for a line in the changelog. Since 10 December 926 commits changed the code of a crate, 692 of them brought a line, and the file has
100,705 words. Who is asked, and how does somebody say "users will not notice this"?

**For asking everybody.** The work is fresh, and on the day of the release nobody remembers. **Against.** Of 30 lines drawn by lot a user would miss 15, and 9 are useless to
everybody (a test bank, a dependency that left, a draft). Who has to write a line each time writes one for nobody.
**For asking nobody** and printing the titles. **Against.** A title is written for a builder, and what broke for a user stands in none.

**Decided: a line is asked for when the change itself shows that users can notice it. `--internal` says that they cannot, with a reason that everybody can read.
What landed without a line stands at the end of the changelog with its title.**

```toml
[changelog]
required_when_changed = ["docs/reference/**", "docs/schemas/**"]      # here every flag, setting, rule and format has its generated page
                                                                      # elsewhere `init` writes ["public-surface"]
```
```text
$ frob land K7Q2HM4 --wait 9m
18:14      quick checks green
E-CHANGELOG-MISSING  the run wrote docs/reference/cli/frob_stale.md anew. Users can notice that, and no line tells them
  for users:         frob changelog new K7Q2HM4 --kind added 'SENTENCE'
  nothing for them:  frob changelog new K7Q2HM4 --internal 'REASON'
result: land refused code=E-CHANGELOG-MISSING
$ frob changelog new K7Q2HM4 --kind added '`frob stale --mine` shows only what waits for you.'
wrote changelog.d/01MB4T0P5E9R3S6V8WXK7Q2HM4.added.md
$ frob land K7Q2HM4                                             # only that file is new: nothing is checked a second time
18:16      landed as 4b1e90c

$ frob changelog show
## 0.534.0, so far
### Added
- `frob stale --mine` shows only what waits for you. (K7Q2HM4)
### Fixed
- Two clones are no longer both told that a ticket is theirs. (M3D8WXA)
### Not for users, says the ticket
- T5R9ENC  `release_all` gets a new name: "a private function"
### Landed without a line
- B6V1JKZ  nested calls in the permission check
- R2N6CFT  doctor names the stale row
result: changelog.show ok version=0.534.0 lines=2 internal=1 without=2
```

**Exact rules**

- **A line is asked for** when the ticket's change touches a file that `[changelog] required_when_changed` names, with what the run has generated (FL11). The word
  `public-surface` in that list stands for the four things of [FL27](#fl27), and `init` writes it.
- **And for a bug, an incident or a security ticket** that changes more than tests, unless the ticket that caused it (`--caused-by`) is in no release yet: then no user ever
  saw the fault.
- It is not asked for because a message reads differently, or because a rule finds more or less. No program can tell whether that matters to anybody.
  Such a ticket may bring a line all the same, and the list of titles at the end is there so that whoever cuts the release sees what is missing.
- `frob land` asks, `check` does not, so a forgotten line costs no second run: what can be seen at home it says before it sends anything, the rest after the quick checks.
  A commit that only adds or changes files in `changelog.d/` keeps the mark of the commit below it, because `frob land` reads these files itself.
  REL003 stays in `check` for the form: one or two sentences for people who use the program, one of the six kinds, a ticket that exists.
- `changelog new K` writes that one file and commits it on K's branch. `frob land` runs the spelling check and REL003 over it before it keeps the mark.
  The line of a security ticket has the kind `security` and stands first on the release page.
- `--internal` writes `changelog.d/<ULID>.internal.md`. `release status` prints these with their reasons, and `release cut` takes them out.
- A line for a ticket that has landed may come with any other ticket.
- Gone: `--no-changelog` with its event (876 of its 976 uses name a clean-up of old tickets), `changelog_exempt_types`, `changelog_tests_only_types`, and the whole
  setting `done_requires`: what shows that a ticket is done says [FL29](#fl29).

**Counted** on the tickets that wrote a line since 10 December: this rule would have asked 56% of them, or half once `--caused-by` is filled in. Of the 30 lines it asks for 10 of
the 15 that a user would miss, and for 2 of the 9 useless ones. The other 5 are changes in what a command refuses or a rule finds.

---

<a id="fl33"></a>

## FL33. Which version of the program judges

**Question.** Two people and GitHub run three versions of frob. One of them has a rule that the others do not know. Who is right, and where does that stand?

**For a line in the settings file.** Everybody reads the same place, and an update is a change like any other, with its findings beside it.
No settings file fits two versions anyway: between two releases of December, one week apart, 51 pages of rules came and two rules went.
**Against.** The number belongs where the installer reads it, as with every other tool, and one computer has one frob for many repositories.
The old line `min_frob_version` was set once and never moved.

**Decided: `frob_version` names exactly one version, and GitHub installs that one. At home any version runs, and says in one line when it is not the one that judges.
Moving the line is a ticket in which both versions judge the same code.**

```toml
frob_version = "0.534.0"          # first line of frob.toml, written by `init`. In grimble.toml it is grimble_version
```
```text
$ frob check                                                          # Ben has 0.535.0 already
this is 0.535.0, and 0.534.0 judges this repository.  ERR009 is younger than that: its 3 findings stop nobody yet
result: check ok by=0.535.0 judged_by=0.534.0 rules=413

$ frob config diff --base origin/main                                 # the ticket that moves the line. On GitHub both versions have run
frob_version    0.534.0 -> 0.535.0                                    config:frob_version needs a yes
  + ERR009      3 findings       shop/pay.py:40, shop/pay.py:71, shop/mail.py:12
  - WEB004      gone             it found nothing here
  ~ LOG001      14 -> 11         three writers more are known
  settings      rules.ERR009.max_age_days is missing:  frob config sync
  ledger        form 9 -> 11:    frob ticket repair, after the landing
$ frob approve config:frob_version --review
```

**Exact rules**

- **One exact number.** No range and no "at least", because a range cannot say who judged. The direction is `any`; without the line it is CFG001. All three programs have one number, so
  one line is enough. `init` writes the number of the program that runs it.
- **On GitHub** the workflow that `init --with ci` writes reads the line of the landing branch and installs exactly that version. A repository whose workflow installs something else gets a
  line in `frob next`.
- **At home** another number is no error. A newer program names the findings of rules that are younger than the line (each rule says since when it exists), and they do not
  count in `errors=`.
  An older one names the rules in the settings file that it does not know, and they count in `not_judged=`.
  frob fetches no other version of itself and starts none: no launcher, no folder of versions.
- **Where no workflow judges** (`quick = ""`), the computer that lands is the judge. There `land` wants the number of the line, otherwise it is `E-VERSION` with the command that installs it.
- **A setting the program does not know:** it compares the numbers first. "This file is for 0.535.0, and this is 0.534.0" helps; "unknown key" does not.
- **The ticket that moves the line** runs both versions over the same code, and the table above stands in the reviewer's packet. What new rules find is repaired or adopted into the
  baseline in the same ticket (`frob baseline adopt RULE --ticket K`).
- **The ledger.** `frob ticket repair` writes a newer form only up to the one that the version of this line reads, and only when that version has its files for every system.
- The result file ([FL30](#fl30)) says which version and which commit judged. The last line has `by=` and `judged_by=` only when they differ.
- **This repository** builds the program it is judged by. Its line says `0.535.0-dev`, which fits every build of that number, a test compares it with `Cargo.toml`, and the pinned
  checker judges ([FL3](../throughput-2026-12/01-design.md#fl3)). `0.535.0-dev` is older than `0.535.0`; today `frob self update` sorts the two the other way round.
- `frob self update` moves the program and never the line. When it finds a newer release than the line, it prints both steps.

---

<a id="fl34"></a>

## FL34. Several projects in one repository

**Question.** A shop, its admin site, a worker and a library for others lie in one repository. The library has a number of its own, the admin site another header.
What may differ, and where does that stand?

**For a settings file in each folder.** Each part sees only its own, as with ruff. **Against.** The answer then hangs on the folder in which somebody types the command, and a
looser rule can hide three levels down. ESLint gave up files that add to each other from folder to folder.
**For a row per project** with a number and a look of its own. It is true for a library that strangers install. **Against.** Milestones, labels, tags and names of pages would all need a
second part, and no repository has asked for it.

**Decided: one settings file at the top, for all three programs, from whatever folder they start. One version number and one `design/`. What a folder may do differently has its
place there already. A package with a number of its own is left alone, visibly.**

```toml
# frob.toml, the only one.   shop/ (Python and React)   admin/ (React)   libs/taxes/ (a package that others install)
[[check.tool]]
def = "tsc"
dir = "admin/web"                              # the same tool twice, each time in its folder
[packs.acme]
from  = "https://git.example.com/acme/rules"
paths = ["shop/billing/**"]                    # a pack for one folder
[rules.NEAT001]
max_lines = 40
exclude = ["libs/taxes/tables/**"]             # a rule that does not fit there
because = "the tax tables are one long list"
[rules.REL002]
exclude = ["libs/taxes/**"]                    # it has its own number
because = "taxes is released by itself, because others install it"
```
```text
$ cd admin && frob check
error[CFG003] admin/frob.toml:1   settings stand in one file, at the top of the repository                     2ab41f07
    rules.NEAT001.max_lines = 60    a rule has one number for all. Its place is  [rules.NEAT001] exclude
    check.exclude = ["dist/**"]     becomes "admin/dist/**" in  [check] exclude
$ frob release cut 2.5.0
      not in this release   libs/taxes (1.5.0): a number of its own
$ crunk show admin/orders.empty                # the shop has a page `orders` as well, so the folder stands in front
```

**Exact rules**

- **The top** is the top folder of git's work tree, for all three programs; without git the highest folder with a settings file. Today grimble and crunk take the nearest one.
  A submodule is a repository of its own.
- **CFG003**, an Error: any other `frob.toml`, `grimble.toml` or `crunk.toml` that git tracks and `[check] exclude` does not name. Nothing in it is read. The message says for each of its
  settings where it belongs. Gone are `[workspace] members`, `nested_config_dirs` and `nested_roots`.
  (This repository has 206 such files, all in tests; 122 of them still have to be excluded.)
- **What may differ by folder,** and nothing else: `dir` and `args` of a tool, and the tool's own settings file; `paths` of a pack; `exclude` of a rule; the rows of COV004, COV005 and of
  `[[tables.NAME]]`; `[grimble] models`, each with its `owns`; `[generated.NAME]`; the lists `required_when_changed`, `needs_review`, `shared_files` and those of `[crunk]`; and a rule that
  the project writes itself.
- **One number.** REL002 judges every tracked manifest that states a version, in each language that `release bump` can write.
  A package with another number stands in `exclude` of REL002 with a
  reason and a yes. Then `release bump` and the tags leave it alone, `release cut` prints it, and VERSION001 judges it by its own number.
  (Today `release bump` overwrites the number of an npm member and says nothing.)
- **One look.** Pages in a folder below `design/pages/` carry the folder in front of their name ([CK1](01-crunk.md#ck1), rule 2), and a folder of drawings may have a header of its own.
  The colours of a second site are an axis like any other ([CK5](01-crunk.md#ck5)).
- **When somebody needs more:** the first repository that wants to release a package with its own number through frob, or has two sites with nothing in common, gets the table
  `[project.NAME]` with `paths`, `version = "own"` and `design = "FOLDER"`. It is thought through ([06-evidence.md](06-evidence.md)) and not built before that day.

---

<a id="fl35"></a>

## FL35. A hole that nobody may see yet

**Question.** Somebody reports a hole in a published version by mail. The ledger is public, every commit names its ticket, and a release takes an hour.
How does the repair reach the users before the recipe reaches everybody else?

**For preparing it in one clone** and sending it when it is ready. One label, one option, no second repository. **Against.** It is tested on one computer, and what broke 0.533.5
did not show on a developer's computer. Every command would have to know what it must not say.
**For a private copy of the repository.** Everything works there as usual, the runs too. **Against.** One more repository, and machines that cost money.

**Decided: a private copy, made for this one case. The ordinary commands repair and test there until the whole run is green. Then one call brings commits and ticket out, and the
ordinary release follows. A small hole, or one that is known already, takes the ordinary way at once.**

```text
# the owner, once the report is judged (SECURITY.md). Not a fork: a fork of a public repository is public
$ gh repo create OWNER/shop-private --private
$ git push https://github.com/OWNER/shop-private origin/main:refs/heads/main origin/frob-tickets:refs/heads/frob-tickets --tags

# in a clone of that copy, a person or an agent
$ frob ticket new --type security --label release:2.4.1 --points 2 --title "The export runs a program from the customer's folder" --acceptance "..."
S3C7KDM  todo
$ frob work S3C7KDM --from release/2.4          # repair, test, `frob changelog new`, `frob land`: all as usual
$ frob release cut 2.4.1
      run 3  RED    windows: `shop init` stops, a fresh machine has no git identity          # outside nobody has seen anything
$ frob release cut 2.4.1
      run 4  green on a91c3f0.  This is a copy: nothing is tagged and nothing published here

# in the ordinary clone, on the day that was agreed with the reporter
16:00 $ frob release cut 2.4.1 --from ../shop-private
      takes  release/2.4 (2 commits) and the ticket S3C7KDM, word for word.  From now on everybody can read them.   run 5240 started
16:52 $ frob release cut 2.4.1
      run 5240  green.  Tag v2.4.1, publishing started
16:55 page   18 files, all sums equal.  Now the owner publishes the advisory
```

**Exact rules**

- **Three questions** decide, and whoever answers the report asks them: Is it in a published version? Can it run foreign code, send out a secret, or write outside of the repository?
  Does nobody know it yet? Three times yes is this way. Everything else is an ordinary ticket in plain words with the label `release:X.Y.Z`. Vague words hide nothing, because the change
  itself shows the hole.
- **The copy is an ordinary repository** with its own ledger and its own runs, so no command has an exception for it. GitHub's temporary fork for an advisory will not do:
  no workflow runs there.
  Workflows that start by the clock, and the one that publishes, say `if: github.repository == 'OWNER/NAME'`; `init --with release` writes that. The copy has no keys to any registry.
- **`release cut V --from PLACE`** is the one new thing. It fetches `release/X.Y` and the ledger from there, takes the new commits and the folders of the tickets they name (one file per
  event, so the ids stay), and sends both in one `git push --atomic`. It refuses, and nothing is sent, when `release/X.Y` here has a commit that the copy lacks, when the copy has no
  green run for exactly this commit, or when GitHub does not answer. `--dry-run` prints every file, test name and text that would become readable.
- **From then on it is FL14:** the run, the tag, the files. So for as long as one run takes, about 50 minutes **[E]**, the repair can be read and not yet installed.
  That is accepted while nobody
  outside depends on these programs; curl accepts up to 48 hours even for grave ones. When that changes, the files of the copy's run are published instead, and minutes are left.
- **Afterwards** the repair goes to `dev-next` with `-x`, first and alone, the other way round than in FL14. The line for users says what to do and stands first on the release page.
  The owner deletes the copy when the patch is out.
- `frob ticket new --type security` prints one line more: "this ledger is public; a hole in a published version that nobody knows yet: SECURITY.md". It stops nothing.
- A run in a private repository uses minutes that are counted. A free account has enough for about one such run a month **[E]**.

---

<a id="small"></a>

## Small points

Proposed by one agent, attacked by a second one. One answer was wrong and is replaced (8); all others hold with the changes the second one asked for.

| | Question | Decided |
|---|---|---|
| 1 | pytest is missing, the Rust tests can run. Stop everything? | No. A runner that cannot start stops only its own tests. The run ends with exit 1 and says `not recorded: python (did not run)`. The close prints it once: the full run covers them |
| 2 | Nine checks that one consumer asked for | A check ships only if a repository that never heard of the consumer can switch it on unchanged. Three stay: CJ3RQQ5, an error text that reaches the screen (SEC105, only for `useState` setters and `this.setState`); S24T511, a rule about `File` sees every tracked file; SSFY6KD, a form field that is wrong and does not say so, as a hint. Six close: AQQHHY0, 30RA4E2, BYF5SEF, 2Z0G51P, CGQFD33, 633VW5W |
| 3 | Who owns UNITY and WEBPERF? | UNITY goes to grimble, WEBPERF's markup rules stay with crunk, its four server rules become ROUTE108, ROUTE109 and, two of them together, the hint SQL108 |
| 4 | "The rule language may be at most 1.5 times slower than hand-written code" | The goal goes, with both races and the workflow that runs them. The measurements of our own code (`bench-pr.yml`) stay. What guards speed is the time budget of the commands (FL13). That both give the same findings is held by ordinary tests over the examples of each rule, not by a command `rules parity`; a difference is PARITY001 |
| 5 | Can a rule be silenced by a cheap edit? | Every example is run once more with comment lines put in; the result must be the same. LARGE001 counts lines that hold code: no blank lines, comments or docstrings |
| 6 | "25 percent fewer test programs" | No number. Twelve programs that can move join another one; the 30 slowest tests say where to work next |
| 7 | A test for code that does not exist yet | Mark it skipped in the runner's own words (`xfail(strict=True)`, `#[ignore = "..."]`, `it.skip`) with `frob:todo K2` above, the open ticket that will write that code ([FL29](#fl29)). K2 hears of it in its own check, before it lands. `frob:pending` is not built, and `non_passing_counts` goes |
| 8 | Caches of repositories that no longer exist | Each cache folder says where its repository lies. When that folder is gone, or nothing was written for 30 days, the next clean-up removes it, on Windows too. (The first answer, no cache for repositories in the temporary folder, would have made our own timing runs cold) |
| 9 | Can a model item name a review as its proof? | No. A review belongs to the ticket and is an event there (FL21). It counts as long as the ticket's changes and the words of the criterion are the ones that were read; the close compares both |
| 10 | A live screen (`frob-live`) | **The owner's question.** Recommended: drop it, a loop over `frob status --view work` does the same. It was asked for on 6 October |
| 11 | When is a sibling program "set up"? | crunk: when `[crunk]` or a file of `design/` that it reads is there (`pages`, `drawings`, `components`, `tokens`, `game`, `assets.toml`). grimble: as soon as the repository has a file in a language it reads; what needs a model waits for one. A setting for a program whose files are missing is an Error with the line to run |
| 12 | Who decides that an exception with a ticket has ended? | The program that reads the line. All three ask one shared function. A stored report keeps how each named ticket stood and is used again only if all stand the same |
| 13 | The document between the programs | `gob.sibling/2`, closed lists, one commit: the findings with `value` and `suppressed`, the `exceptions` of all kinds, `hints`, `owed`, `duties` (D60), its half of a reviewer's `packet`, and the views that are drawn and not built. So frob needs no second command. Today three ordinary cases make frob refuse the whole report: a baselined finding, a comment read by crunk, an `exempt` written with a rule |
| 14 | Does a ticket that changes only documentation skip checks? | No. "New against the base" is one function, used by the check and by the landing, so old findings do not disturb it |
| 15 | Do links to a name in the code hold? | Yes. A link `name:shop.pay.refund` is compared with the base like every other tie (FL21): the thing changed its shape, the text did not. Nothing is stored. An example block that runs a command says which exit code it expects. The mark `frob:describes` goes: no page carries one |
| 16 | Which comes first: agents may approve exceptions, or exceptions need approval? | The first. EXC018 is switched on when `frob approve accept:... --review` works |
| 17 | A ticket names its files. May its change touch others (SCOPE001)? | Yes. The files named before the work are a guess: 1,350 of 2,044 tickets changed them while they were being worked on, 5,477 times in all. From the first push on frob reads the files of the try from git and sorts the list by them. The review says "3 files outside the named ones". SCOPE001, `lease widen`, `--from-diff` and the label `creates:` go. The option is called `--touches`, because all ten readers of a test took every other word for a limit, and each answer says "a guess, it limits nothing" |
| 18 | An audit asks for a rule, and the builder repairs the four places instead | The recommendation becomes a design row of the model with `delivers rule SHOP007` (D48). The ticket `implements` that row, and the line in the audit names the ticket. PM038 then refuses the close until a rule with this number is in force. A repair is a ticket of its own |
| 19 | Things that say what another one says already | They go. **`invariants/NAME.md`, the comment `frob:invariant` and INV001:** what has to hold is an `invariant`, a `never` or a `claim` of the model, with the test that shows it, and `explain PLACE` prints it for whoever works there. No page lies in that folder, and the one comment in our code is an explanation. **The ticket types `invariant` and `custom`:** one ticket of 5,294 has one of them; it becomes a `task`. `incident` stays, because the rules on regressions and patches name it. **Comments of the kind `question` and `answer`:** nobody ever wrote one. A question for the owner is an open `sorry` that `frob owner` lists (D48), any other is a plain comment. What stays is `[check.NAME] exclude_also`: `[check] exclude` holds for all three programs, `[rules.ID] exclude` for one rule, and this one key for one program (the file of this repository uses it for 15 folders). It is the only key of these tables |
| 20 | Who starts the tools of `[[check.tool]]` when several programs read the same file? | The program whose name the settings file bears: with `frob.toml` only `frob check`, in a project without frob `grimble check` or `crunk check` (`grimble.toml`, `crunk.toml`). Otherwise `grimble graph show` would start cargo, as it once did. Whoever does not start them says nothing about them, because the host counts them in its own last line |

---

## What this changes in decisions that exist

| Where | Change |
|---|---|
| FL2, builder's recipe | `frob work` and `frob sync` take the place of `git switch -c` and `git push --force` |
| FL3, rule 4 | for a ticket that changes a rule both checkers run, the pinned one and its own (FL19) |
| FL4, rule 6 | reviews of exceptions and of the checks come before the batch; the yes on a criterion may come later (FL15) |
| FL4, rule 7 and the landing | `git cherry-pick -x`, `git push --atomic`. `frob land` replaces `land --train`, `train run` and `train drain`, one step per call (FL30); a ticket that must not land gets a no (`frob reject ticket:K`) |
| FL6, rules 3 and 5; FL10, rule 4 | what shows it: the tests that came with the ticket, read from git (FL29). What ran on a computer at home closes nothing where a workflow tests the branch (FL28) |
| FL5, rule 1 | the ledger's doctor leaves the full run (FL17) |
| FL7 | the value on the base decides about `[land] untested_max`, and 0 means that nothing lands while anything is untested; a part of the tests that is missing twice counts as a red run (FL28); a no after the landing is treated like a red test (FL15); how a repair is known and who takes the revert (FL30) |
| FL8, rules 1 and 5 | old debt is counted per place, and a finding on a line of this change is always new (FL22); the subject is `baseline:TOOL.RULE.TICKET` |
| FL9, rule 1 | the list ships with the program, one row per tool; `[ci] needs_review` adds a project's own files (FL19) |
| FL9, rule 2 | a change to a workflow needs its yes before that run (FL19) |
| FL9, rule 3 | the line about a vanished test is a waiver with a yes; a rename needs nothing (FL28) |
| FL10, rules 1 and 2 | asked are the bugs landed since the last run; a tree that does not build is repaired once. The list is uploaded like the others, and `frob sync` writes it |
| `evidence-classes.md` 3.1, 3.2, 4.3, 5.2 to 5.5 and the table of attacks in 6 | evidence by a command and `--no-evidence` go, a waiver is for one thing (FL29); landings are read from git; a reopened ticket needs new proof; the kind `observed` (CK11); what PM007 and PM026 caught stands in the close (FL27) |
| `distributed-tickets.md` 3 | claims, merging, form number, foreign copies (FL16 to FL18) |
| `tickets.md` 3, 6, 7 | states, done requirements, the gate on a red base |
| `drift-lock-v2.md` | becomes a page about the two files of FL21. The owner's ruling that the tutorial is reviewed stays (FL21) |
| `security.md` 2.2, 2.4, 2.7, 2.11 | tools, settings, the mirror's key. The user's own allowance on a computer stays, as `frob trust` |
| `independent-approval.md` 5.2, 7, 12.2 | a yes is a file and no row in the lock; a no is an event; `approve revoke` goes. Decision 2 (one person alone, `--override-self`) stays (FL21) |
| the owner's ruling of 2 October on settings (`architecture.md`) | kept: what decides something stands written out in the file (FL31) |
| `config-consolidation.md` 4.1 | `[check.<product>]` keeps the one key `exclude_also`; the program that names the file starts the tools (small points 19, 20); no nested settings files and no `[workspace]` (FL34) |
| `packs-and-plugins.md:88-106` | kept: no file in a subfolder changes what applies there. Now it is an Error instead of a line in the log (FL34) |
| `update.md`, `charter.md:228` | the version line and the workflow that reads it (FL33); all three programs have one number |
| `SECURITY.md` | which report goes the private way, and what a reporter can expect (FL35). Its sentences on `command`, `process_spawners`, `ref_mode`, `land --push` and `pack trust` go with those things |
| `code-model.md` 4, `binding-corpus-and-open.md` | the comment `frob:invariant` goes (small point 19) |
| `config-consolidation.md` 4.8 | one list of reviewers, as decided, under the name `[reviewers.NAME]` (FL31). `frob init` no longer writes the first name, and an empty list means that nothing waits, not that nobody may say yes (FL21) |
| the owner's rules on claims (`RR15A7Z`) | kept: somebody else's claim stops nobody on their own computer, idle time is what this clone has seen, an epic takes what lies below it (FL16) |
| `cli-contract.md`, `refactoring.md` | `--apply-plan ID`, one last line `result:`; no rows of the lock are rewritten |
| `grmb-selectors-exceptions.md` 7 | `defer` and `hotfix` go |
| `adoption.md` | `ADOPT-CLAIM` and `ADOPT-REGRESS` go; a lower level is a looser setting |
| `verb-cohesion.md` | the grammar stays; the list of verbs is [08-commands.md](08-commands.md) |
| `pm-and-releases.md`, `distributed-sprints.md` | metrics, exit criteria, ranks and planning rules go; REL003 asks by what changed, not by the type of the ticket (FL32) |
| `authoring-surface.md` 13 | `frob feedback` is not built (FL18) |
| owner, 6 October (D105) | the live screen: a question, see small point 10 |

## What could go wrong

- **Everything rests on GitHub**: claims, marks, results. When it is down, nobody can take a ticket safely and nothing lands. Builders go on.
  The claim is plain git and works on any host; the rest does not.
- **What a commit says is the record.** A commit that lands in an emergency without naming its ticket leaves the ticket "not landed".
  74 of 1,087 code commits since 10 December name none; the quick checks refuse them from now on.
- **Reviewers who say yes to everything.** Then the files look like proof and are paper. Against it:
  few questions, the changed lines and the lost findings stand inside each question, and planted bad changes measure the reviewers.
- **A test that proves nothing closes its ticket.** Git knows that the test came with the change, not that it fits the sentence.
  For bugs the run without the fix shows it; for tasks only the draw in FL29 and the reviewer of the change do.
- **No lock on files.** Two agents may rewrite one function on the same day. The number to watch stands in FL16.
- **`--without-claim` becomes the habit.** `status --view work` counts such tries; more than one in twenty, and the idle times are too long.
- **The model as a planner** is only as good as its files, parents and links. 1,250 of 1,652 open tickets name no file today. `frob next` asks for them, the most wanted one first.

## Left for later, on purpose

These two were not argued out. The sentence is what holds until somebody needs more.

- **A bad release that is out already.** The repair is the next patch (FL14), and there is no command that takes a version back. `frob release cut` of that patch prints what only a
  person can do: `cargo yank` for each crate, "yank" on the project's page at PyPI, and the word "withdrawn" on the release page. After the second time by hand it becomes a command.
- **A service without files.** `[ci] publish` names the workflow that deploys, and a check of the project at its end takes the place of the job `public`.
  The way back is the same workflow with the last tag. More than one stage is not designed.

## Looked at and left alone

- Signing the files of a release (sigstore). Good, small, and a ticket of its own later.
- Merging clones with rules that need no order. It works for text; it does not decide who holds a ticket.
- Files of the dev release as a release. They say `-dev`, come from other commits, and other tickets could write into their cache.
- A second job that tries the ticket's own checks. Two answers to one question.
- A command that writes an exception. It would make the easy way out one word long.
- A list of folders that "go out as they are" (`public/`), with a look at each change. An agent answers every look with a sentence, and owners, scripts and pictures there
  are checked already.
- `frob:ticket` above a test as proof. It says for whom the test was written, not what it shows.
