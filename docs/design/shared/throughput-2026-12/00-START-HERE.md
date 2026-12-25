# More work through the pipe: how tickets land from now on

> **Status:** draft | **Owner:** frob | **Decisions:** the owner said yes to questions 1 to 4, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

**Agreed, not built yet.** This plan of 24 December 2026 says how work lands without running all tests first, without building on the PC, and without doing the same work twice. The owner said yes to [questions 1 to 4](#what-the-owner-decided) the day after. Nothing of it is built, except where it says so.
The folder is meant to disappear: the ticket lists as soon as the tickets are in the ledger, the rest when the last of them is closed.
It follows [throughput.md](../throughput.md) (the audit of 18 December) and changes a few decisions of [evidence-classes.md](../../frob/evidence-classes.md).

| File | Read it for |
|---|---|
| this page | the answers, the order of work, what the owner decided |
| [01-design.md](01-design.md) | the 13 decisions, each with both sides, a snippet and the exact rules |
| [02-tickets.md](02-tickets.md), [tickets.json](tickets.json) | what to create, change and close; the new text for the two procedures |
| [03-evidence.md](03-evidence.md) | what was measured and how; what other teams do, with who says so and how far to trust it |

## The answers

**Can work be accepted without running all the tests? Yes.** Only 1 ticket in 100 breaks a test that was green before. But 1 ticket in 4 brings an error that a quick check finds. So the quick checks come before landing, and all the tests come after it, for several tickets at once.

**Should CI be a batched acknowledgement? Yes, for tests.** One green run confirms every ticket up to its commit, and a red one still confirms all tickets that the failing test cannot reach. At most 24 landed tickets may wait for their confirmation.
**No, for static errors**: with one in four tickets affected, a batch would nearly never be clean. Since 19 December 66 runs on `experimental` finished and none was green. In 45 of them nothing was wrong but static errors and tests that read the repository; most quick checks take a minute or two.

**What about the evidence levels?** They fit without a change to the levels themselves. Of 724 tickets since 10 December, 23% could close the moment they land, 44% when an independent reviewer says yes, and only 33% need a test result, mostly bugs. The full run delivers that result; nobody starts a test for it.

**What slows development down today?** Not the landing: half of the finished commits land at once, the rest after 5 minutes. It is this:

1. The PC can do one heavy build at a time, and each ticket needs about 9 minutes of it. At 45 tickets a day that is about 7 hours of standing in line **[E]**.
2. Errors that a one-minute check finds are found after the landing, one hour later, by a run that takes 45 minutes. A quarter of all commits only repairs or updates something.
3. The self-check takes 13 to 24 minutes, because each run builds it anew and starts from nothing. With a saved program and a saved cache it takes 34 to 51 seconds. No secret key is needed for that (FL3).

**How do others do it?** The careful accounts agree on five things. The sources are in [03-evidence.md](03-evidence.md).

- They keep the gate before the merge short and move the slow tests behind it (Google, GitHub, Gas City, Facebook).
- They do not let every agent compile (the Bun port, Huntley).
- They stop an agent after two failed rounds and give the ticket to a person (Stripe).
- They accept a few breaks, and give each one an owner and a deadline (Google, GitHub). Where nobody owns the red, it stays red: OpenClaw had 46 green runs out of 2,159.
- They pay for it. In 806 projects that took up an agent tool, warnings rose 30% and complexity 42%. Nobody has measured "test before" against "repair after" directly.

## The way of a ticket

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

All of it runs on GitHub's machines, which cost nothing for this repository. On the PC: editing, `cargo check` for one crate, one named test.

## What to do, in this order

**First the paperwork:** close, change and create the tickets in the order that [02-tickets.md](02-tickets.md) gives at the top. That is one sitting. Then the work, step by step:

| Step | What | Tickets | How you see that it works |
|---|---|---|---|
| 0 | **Bring the two branches together.** They split on 23 December: `experimental` lacks 116 commits that no CI run has ever seen, `dev-next` lacks 37, and at least 10 files conflict | FN02 | one full run on the merged commit, with today's CI; each red check has a ticket |
| 1 | **Settings and text**, no new code: warm build folders on, one retry, runs no longer cancelled, every step reports, the new text for the two procedures | FN01, FN03, 0P0JKSZ, 6P66K5V | builders run no suites; no run hides its test results |
| 2 | **Quick checks on GitHub**, with the pinned checker | FN04, FN05, FN06, 8E4NFRH, H4C0KCZ | half of them finish within 10 minutes; fewer than 1 in 10 landed tickets brings a static error |
| 3 | **Full test run on `dev-next`**, slow lane, one writer for the build cache | FN07, FN08, FN09 | several times a day a new commit has the mark "all tests" |
| 4 | **Tickets close by themselves** from the results of the full run | A9JS95F, JD9KGJA, FN10, FN11, FN16 | nobody starts a test in order to close a ticket |
| 5 | **Limit, search for the cause, landing command** | FN12, FN13, TTT7E5Z | `frob train status` names the likely cause of a red run |

Steps 0 to 3 bring most of the speed. The limit of 24 untested tickets starts with the first green full run of step 3, not earlier. FN14 (COH001 and tests) waits for nothing and can go in at any time.

**If only three things get done:** FN02, FN04 with FN05, FN07.

## What the owner decided

The owner said yes to questions 1 to 4 on 25 December 2026, as recommended.

| | Question | Decided | Why it was the owner's |
|---|---|---|---|
| 1 | May landing go on while `dev-next` is red? | **Yes**, with an owner, 30 minutes to repair or revert, and at most 24 untested tickets | it replaces the owner's rule of 9 October, "stop the line when it is red" (FL7) |
| 2 | Shall COH001 stop judging test functions? | **Yes** (FN14) | the owner's rule. It caused 21% of all new errors and cut 240 tests into 628 pieces (FL12) |
| 3 | May the pinned checker run on the PC with less than 8 GB free? | **Yes**, from 4 GB on, one at a time. The guard on the PC changes when there is a pinned checker (FN04) | the guard refuses it today. It needs 2.7 GB, and builders see errors before they push |
| 4 | New text for the two procedures (landing, builder brief) | **Yes**, as in [02-tickets.md](02-tickets.md#5-text-for-the-procedures). The two files are not changed yet | they are the owner's files |
| 5 | More build cache than the free 10 GB | **Still open**, nothing to decide yet. First stop storing 2.2 GB that nobody needs (FN09). If it is still full after that: 30 GB more cost about $2 a month | it costs money |

Everything else follows the ruling of 17 December: open points go to the coordinator, with the recommended answer.

## What is not proven

- **How long the quick checks take on GitHub.** 10 minutes is an estimate from the times of the single steps. How long the structural tests take to compile alone is unknown. Measure that first.
- **How many errors they catch.** 90% of the new errors came from rules that had not changed in that push, so an older checker finds them. That a saved checker does so in daily use is not shown.
- **How many tickets break a test.** 4 of 447 is a lower bound: in 21 of 66 red runs an earlier error hid the tests. At three times the rate, 84 of 100 full runs would still be green instead of 93 **[E]**. Broken machines come on top: 4 of the 66 runs were red for "other" reasons.
- **The saved cache on another machine.** The code allows it, and every GitHub machine uses the same paths. Nobody has tried it.
- **GitHub's limit of 20 jobs at once.** It stands in GitHub's table for free accounts, which does not mention public repositories. The most ever seen here is 18.
- **Room for more builders.** 6 to start with is a guess. The next limits are the coordinator's time and the quality of the tickets.
