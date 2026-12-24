# Grimble language review, December 2026

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here, none accepted yet | **Audience:** contributor | **Implementation:** planned

**This is a proposal, not the current language.** It was written from the design pages at commit `d115f8a6a39` of `lognd/frob`. No tool has parsed any snippet, and no build,
test or `frob` command was run, except for the fix in N30. Four files it cites as `platform/...` exist only on the owner's local branch `design/platform-stress`.

| File | Read it for |
|---|---|
| [01-decisions.md](01-decisions.md) | the 31 decisions, each with both sides, a snippet and the exact rules |
| [02-tickets.md](02-tickets.md), [tickets.json](tickets.json) | what to create, change and close |
| [03-evidence.md](03-evidence.md) | word tests and published sources |
| [04-worked-example.grmb](04-worked-example.grmb), [.grl](04-worked-example.grl) | one feature in the language after the changes |
| [05-cohesion.md](05-cohesion.md) | how the parts join, every development step, deployment and operations |
| [06-cheat-sheet.md](06-cheat-sheet.md) | the whole language on one page |
| [07-repairs.md](07-repairs.md) | pages that contradict each other, with the fix for each |

## For the coordinator

1. Read this page, then [02-tickets.md](02-tickets.md). Open a decision only when a ticket names it.
2. Post the answers of its section 5 on the gate ticket (R31, `01MA2YSX9H95CRRS2H5TRB622R`). That unblocks the tickets of the stress test.
3. Close, then change, then create, in the order given there. `tickets.json` has the same data for a script.
4. Where the repository has moved on since that commit, the repository is right: adapt the ticket and say so in it.
5. The rules of the repository still hold: independent approval, no approving your own work, no co-author lines in commits.
6. The plan is finished when the bank example runs clean and every way of breaking it gives the finding listed for it (N29).

**One thing should not wait for any of this: N30.** A permission to run text as code is meant to need two reviewers, but the rule looked for the name `eval` and the permission is called
`code.eval`, so one reviewer was enough on every node that is not `trusted`. The fix is written and tested on the branch `fix/code-eval-two-reviewers`. It still needs its ticket, its
changelog entry and landing.

**If only five more things get done, take these, in this order.**

| | Tickets | Why first |
|---|---|---|
| 1 | the words: N04, N05, N06 | everything later is written in them, and renaming is only free before version 1 |
| 2 | stored things: N09, R01, R04, N11 | the biggest gap; it catches the refund mistake in the design's own example |
| 3 | who may, and whose: R05, N15 | the most common hole in web software |
| 4 | order claims: N16 | small, and it catches the most dangerous quiet edit: a new way around a check |
| 5 | one word list: R13, then R12 | the rule language sees the whole model, and docs stop drifting |

## The answers

**Is it as powerful as it can be?** No. The core is strong, but it looks at one run of one scenario. It could not say what happens to a thing that lives longer than a run,
"once" *per what*, which step must come before which, who may do something, or what goes on after the merge. Five additions close that: `entity`, `per KEY`, order claims,
`only`, and `job` with `monitored_by`.

**Do the parts work together?** Mostly. Four places did not join: requirements and goals, prevention and proof, several steps on one stored thing, and everything after the merge.
The proposal joins all four. [05-cohesion.md](05-cohesion.md) follows one feature through 22 stations.

**What feels underdeveloped?**

- *The rule language.* Its core is sound, but it hardly sees the model, cannot share definitions, and reads a quoted pattern differently from the model. D13 to D17 fix that.
- *Shipping and running.* D25 to D29.
- *Concurrency:* it said "once" without saying per what. D02.

**Is the grammar natural?** For the most part. Fresh readers understood most forms at once, also the odd-looking ones (`-!>`, `endorse`, `declassify`). Seven forms get new words
because half of the readers or more did not fully understand them, and an eighth because its word is needed elsewhere. A list may now stand wherever one name can. After one page, five fresh models wrote
a small system with 54 of 60 points right.

**Do several things express one idea?** Yes, ten times. "Must not" had four forms, the time a user waits had three sums, "only these" had three spellings. The table is in
[05-cohesion.md](05-cohesion.md) section 7. In total 28 kinds of top-level items become 23, although `entity` is new.

**Should there be another facet?** Four: stored things (`entity`), hostile use (`adversary`, `blocks`), who may do what (`only`, `owner`), and running it (`job`, `monitored_by`). None is a
separate document. Each hangs on goals, steps and scenarios that exist already.

**Do the V-model, use cases and capabilities change?** All three, and none is replaced. V-model: two clearer names, five unused levels go, rows may serve a user's goal. Use cases: the
attacker, rights, "more to do", and a check of every path against the states of the thing. Capabilities: one sentence for "must not", and doors for shared code. Denying by
default stays as it is.

**Is a step of software development missing?** After the changes, none that a file in the repository could show. I compared with five published lists. Left out on purpose, with
reasons: on-call, capacity and cost, test data, people and contracts.

**Are deployment and operations covered?** Before: only partly. After: the order of the pipeline, moving old rows, two versions side by side, flags that end, alerts, and what
blocks a rollback are in the language. Percentages, copies, health checks and regions stay in the deployment files, and a pack compares those files with the model.

## Where I am least sure

| Decision | What could be wrong | Look again when |
|---|---|---|
| D01, the walk over the states | too slow, or too many findings on things with many states. It follows one run: what another run does in between it cannot see | N11 is measured on this repository. Stage 1 is useful without it |
| D07, hostile use | the list of harms is only as good as its author | nobody has added a harm in three months |
| D15, reach over the model | slow on large models | R23 is measured |
| D19, doors | a door hides how much its caller can do | a review misses something behind one |
| D27, pipelines | `if:` conditions are a language of their own | more than a few jobs end as Unresolved |
| D30, D31, new words | tested with models, not with people | three developers have read the one-page sheet |

## What only the owner can do

- **Answer the product questions** D1 to D5 and D7 to D9 in section 9 of `platform/stress-findings.md`. They are about Codeville. No language ticket waits for them.
- **Push the branch** `design/platform-stress`, or say that its files stay private. Then the citations need one sentence.
- **Look at two tickets marked OWNER-OWNED** (`01M3AXSD9CVW9D2MD43BSEV8PW`, `01M3AXSDAQKCZWGY6XWJFZHKS8`). This review drops them, because deployment files say the same (D28).

## Settled before, and not touched

The symbols `->`, `=>`, `-!>` - four words for debt (`sorry`, `accept`, `assumed`, `exempt`) - what the tool cannot decide is a finding - two results, Error and Unresolved - every new word needs
a finding when it is broken and one when it is not needed - native rules stay native, with a second form in the rule language - two reviewers only for starting programs, running text as code, open network
access and any permission of a `trusted` node - no register of decisions - no item for deployment.
