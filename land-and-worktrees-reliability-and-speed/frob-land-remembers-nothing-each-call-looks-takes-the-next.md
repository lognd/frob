+++
id = "01MA66P7P10ZVZVHKD7TTT7E5Z"
title = "`frob land` remembers nothing: each call looks, takes the next step and returns"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T03:49:19Z"
updated = "2026-12-25T14:49:08Z"
labels = ["standalone"]

[[links]]
kind = "blocked-by"
target = "01MANH35Q8T3JRXR62RM3C4TJB"

[[links]]
kind = "blocked-by"
target = "01MAPT9854EX9T5ZMZDRTR9H3Q"

[[links]]
kind = "blocked-by"
target = "01MAPT9ZKM34MHF39S5DD1WMSJ"

[[acceptance]]
text = "`frob land K` sends what of K is not sent, starts its quick checks and says `state=checking`. A try whose newest commit has no quick checks joins no batch"
bound = false

[[acceptance]]
text = "Two calls at the same time from two clones build one batch: it is called `batch/<first 8 of the tip>.<round>`, and the second one goes on with the branch that is there"
bound = false

[[acceptance]]
text = "One green try on the tip lands as it is. Up to `[land] batch_max` land as one batch with one push: a repair first and alone, then `critical`, then what turned green first"
bound = false

[[acceptance]]
text = "An error that names a file takes out the ticket that changed it, its newest commit gets the mark `batch` = failure, and the others go on in the next round. A batch that is red and names no file runs once more; red again ends with `broken`, and nobody leaves"
bound = false

[[acceptance]]
text = "`ok` only when everything asked for has landed; otherwise `no` with `state=` `checking`, `red`, `waiting`, `in-batch` or `stopped` and the line to type next. `--wait 9m` returns as soon as there is something to do"
bound = false

[[acceptance]]
text = "When somebody else landed meanwhile, the push is refused and the next round stands on the new tip; a batch on an old tip is deleted once its checks have ended"
bound = false

[[acceptance]]
text = "What a call decides on is read after it has the local lock, which it holds only while it writes: a ticket that was closed or opened again while it waited is seen (test)"
bound = false

[[acceptance]]
text = "A git step that fails while the batch is put together (a cherry-pick that cannot be taken back, a reset) stops everything: nothing is pushed, shown by a test with a git that fails"
bound = false

[[acceptance]]
text = "Gone: `--train`, `train run`, `train drain`, `[land] train`, the queue files, the watchdog, `block_branches`, `require_base_green`, `block_on_unknown_ci`, `ci_required`, `ci_ignore`, `--override-base-ci` and the three codes `E-LAND-BASE-RED`, `E-LAND-BASE-CI-UNKNOWN` and `E-LAND-BASE-CI-INFRA`. An old name is answered with the new line"
bound = false

[[acceptance]]
text = "Nothing is compiled on the PC where a workflow does the checks"
bound = false

[[acceptance]]
text = "Gone as well: the run of deferred tests on the PC before a landing, the results of kind `train` and `E-LAND-TRAIN-UNNAMED-FAILURE`, built on 25 December by the older text"
bound = false

[[acceptance]]
text = "A try that does not apply outside `[land] shared_files` leaves the batch. Its mark `batch` = failure names the file and the other ticket in place of a run, the answer prints `git rebase` with the landing branch, and the others go on (test)"
bound = false

[[acceptance]]
text = "`frob land A B` does the first line for each of them and says `ok` when all have landed"
bound = false
+++

Branches, marks and runs say where a landing stands, so whoever types `frob land` next goes on, on any computer. The table in FL30 is the whole behaviour, from the top; `frob land K` also says that K is finished. It picks with `git cherry-pick -x` and moves the landing branch and deletes the tries with one `git push --atomic`. The words come from FL30, the order of a batch from FL4. Needs M3C4TJB (quick checks) and F48 (~RTR9H3Q) (the file that says how a run ended).

Why this text is new: FL30 takes the place of the train: no queue file, no watchdog, no program that stays. Decided in FL30,FL4,FL15,FL16 (docs/design/shared/open-points-2026-12/04-frob.md#fl30, #fl15, #fl16; docs/design/shared/throughput-2026-12/01-design.md#fl4). Takes away: `frob train drain`, `frob train run`, `frob land` `--enqueue-only` `--no-changelog` `--no-evidence` `--offline` `--outcome` `--override-base-ci` `--profile` `--push` `--reason` `--relaunch`, `[land] block_branches, require_base_green, block_on_unknown_ci`, `[land] ci_ignore, ci_required`, `[land] train`. The old text stands in the history of this ticket.
