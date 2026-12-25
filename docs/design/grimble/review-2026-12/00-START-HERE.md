# Grimble language review, December 2026

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here; the owner said yes to D48, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

**This is a proposal, not the current language.** It was written from the design pages at commit `d115f8a6a39` of `lognd/frob`. No tool has parsed any snippet, and no build,
test or `frob` command was run, except for the fix in N30. Four files it cites as `platform/...` exist only on the owner's local branch `design/platform-stress`.

| File | Read it for |
|---|---|
| [01-decisions.md](01-decisions.md) | the 48 decisions, each with both sides, a snippet and the exact rules |
| [02-tickets.md](02-tickets.md), [tickets.json](tickets.json) | what to create, change and close. Section 0 says what is left to enter |
| [03-evidence.md](03-evidence.md) | word tests and published sources |
| [04-worked-example.grmb](04-worked-example.grmb.txt), [.grl](04-worked-example.grl.txt) | one feature in the language after the changes. The files end in `.txt`, because `grimble check` reads every `.grmb` file and does not know these words yet |
| [05-cohesion.md](05-cohesion.md) | how the parts join, every development step, deployment and operations |
| [06-cheat-sheet.md](06-cheat-sheet.md) | the whole language on one page |
| [07-repairs.md](07-repairs.md) | pages that contradict each other, with the fix for each |
| [08-real-defects.md](08-real-defects.md) | what the language would have done with about 100 defects that really happened |
| [09-open-questions.md](09-open-questions.md) | every open question on the design pages, answered |

**Two looks.** D01 to D31 came from reading the design. D32 to D48 came from the open tickets, the open questions and the real defects, after the first version was published.
Both are in the ledger since 24 December 2026; section 0 of [02-tickets.md](02-tickets.md) says what is left.

## For the coordinator

1. Read this page, then section 0 of [02-tickets.md](02-tickets.md): it says what is left to enter. Open a decision only when a ticket names it.
2. `tickets.json` has the same data for a script. `created_as` and `entered` mark what exists.
3. Where the repository has moved on since that commit, the repository is right: adapt the ticket and say so in it.
4. The rules of the repository still hold: independent approval, no approving your own work, no co-author lines in commits.
5. The plan is finished when the bank example runs clean and every way of breaking it gives the finding listed for it (N29).

**If only six things get done, take these, in this order.**

| | Tickets | Why first |
|---|---|---|
| 1 | the words: N04, N05, N06, N36 | everything later is written in them, and renaming is only free before version 1 |
| 2 | what really runs: N31, N32 | one rule, no new word. It found the most real defects of all new rules: whole features that were built, tested and never switched on |
| 3 | stored things: N09, R01, R04, N11 | the biggest gap in the design; it catches the refund mistake in the design's own example |
| 4 | who may, and whose: R05, N15, N43 | the most common hole in web software |
| 5 | order claims: N16 | small, and it catches the most dangerous quiet edit: a new way around a check |
| 6 | one word list: R13, then R12 | the rule language sees the whole model, and docs stop drifting |

## The answers

**Is it as powerful as it can be?** No. The core is strong, but it looks at one run of one scenario. It could not say what happens to a thing that lives longer than a run,
"once" *per what*, which step must come before which, who may do something, or what goes on after the merge. Five additions close that: `entity`, `per KEY`, order claims,
`only`, and `job` with `monitored_by`. The second look adds what real defects asked for: the program has to reach what the model names, a failed call needs an answer, a field can be
more secret than its record, strangers meet a `limit`, and what code does in a browser needs a permission.

**How much does it catch?** Less than one would hope, and it is good to know. Of about 100 real defects it reports 10 or 11 by itself, and about 20 more if somebody writes the matching line.
Before the second look it was 0 to 2, and 7 or 8 more with a line. Most of the rest belongs to lints, end-to-end tests and people. [08-real-defects.md](08-real-defects.md) has the list.

**Do the parts work together?** Mostly. Seven places did not join, among them requirements and goals, prevention and proof, several steps on one stored thing, the model and what really runs, and
everything after the merge. The proposal joins them. [05-cohesion.md](05-cohesion.md) follows one feature through 27 stations.

**What feels underdeveloped?**

- *The rule language.* Its core is sound, but it hardly sees the model, cannot share definitions, and reads a quoted pattern differently from the model. D13 to D17 fix that.
- *Shipping and running.* D25 to D29.
- *Concurrency:* it said "once" without saying per what. D02.
- *Failures in the code:* the model said which outcomes exist, but nothing compared them with the errors a call can raise. D34.

**Is the grammar natural?** For the most part. Fresh readers understood most forms at once, also the odd-looking ones (`endorse`, `declassify`). Seven forms get new words
because half of the readers or more did not fully understand them, and an eighth because its word is needed elsewhere. A list may now stand wherever one name can. After one page, five fresh models wrote
a small system with 54 of 60 points right, and three more a new one with 35 of 39. In that last round no line had a wrong meaning.

**Do several things express one idea?** Yes, fourteen times. "Must not" had four forms, the time a user waits had three sums, "only these" had three spellings. The table is in
[05-cohesion.md](05-cohesion.md) section 7. In total 28 kinds of top-level items become 21, although `entity` is new.

**Should there be another facet?** Four: stored things (`entity`), hostile use (`adversary`, `blocks`), who may do what (`only`, `owner`), and running it (`job`, `monitored_by`). None is a
separate document. Each hangs on goals, steps and scenarios that exist already.

**Do the V-model, use cases and capabilities change?** All three, and none is replaced. V-model: two clearer names, five unused levels go, rows may serve a user's goal, and the plan of work stays in the
ledger. Use cases: the attacker, rights, "more to do", errors tied to outcomes, and a check of every path against the states of the thing. Capabilities: one sentence for "must not", doors for shared
code, and names for browser effects. Denying by default stays as it is.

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
| D32, what the program reaches | a framework that starts code in a way the tool does not know: then live code looks dead | more than one finding in twenty is wrong on a real project |
| D34, errors and outcomes | the quick answer `f_mail fails => ok` silences the finding and keeps the defect | reviews wave such lines through |
| D36, where a secret goes | the tool loses a value in dictionaries and JSON | N37 is measured on Python and TypeScript |
| D40, limits | an agent can write a limit of a million | nobody ever hits one |

## What only the owner can do

- **Answer the product questions** D1 to D5 and D7 to D9 in the findings of the product's own stress test. They are about the product. No language ticket waits for them.
- **Push the branch** `design/platform-stress`, or say that its files stay private. Then the citations need one sentence.
- **Look at two tickets marked OWNER-OWNED** (`01M3AXSD9CVW9D2MD43BSEV8PW`, `01M3AXSDAQKCZWGY6XWJFZHKS8`). They were closed on 24 December, because deployment files say the same (D28). Reopen them if that is
  wrong.

**Settled:** the owner said yes to D48 on 25 December 2026. The plan of work stays in the ledger. That replaces three of the owner's rulings of 2026-12-17: rows 1 and 12 of `work-truth.md` section 10, and row 2 of
`authoring-surface.md` section 12.

## Settled before, and not touched

The symbols `->` and `=>` - four words for debt (`sorry`, `accept`, `assumed`, `exempt`) - what the tool cannot decide is a finding - two results, Error and Unresolved - every new word needs
a finding when it is broken and one when it is not needed - native rules stay native, with a second form in the rule language - two reviewers only for starting programs, running text as code, open network
access and any permission of a `trusted` node - no register of decisions - no item for deployment.
