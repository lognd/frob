# Where the numbers and the outside advice come from

> **Status:** draft | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Read this page only when you doubt a number or a source. It goes when the folder goes.

## How it was measured

Read-only, on 24 December 2026: git history of `dev-next` since 10 December (1,366 commits), the ledger (724 tickets named by those commits), and the logs of the CI runs since 12 December (167 self-check logs). No build and no check was started for it.
[throughput.md](../throughput.md) has the measurements of 18 December; "audit" means that page.

- **Which step was red** comes from the job logs. A step after a red step often did not run, so its numbers are lower bounds: 21 of the 66 red runs show no test result.
- **Which ticket brought an error** is the first pushed commit range in which its fingerprint appears. That is exact for the push and approximate for the ticket.
- **A ticket "breaks a test"** when the test was green in the last run that had results and a later landing had to repair it. Tests that read the repository are counted as static errors.
- **Which tests a change reaches** follows the crate dependencies of `cargo metadata`. The real number is lower, because nobody uses all of a crate.
- **The limit of 24** comes from replaying 687 real landings with made-up breaks (1 in 100), flakes (2 in 100) and 40 minutes per repair, five rounds for each setting.

## The numbers

| What | Number |
|---|---|
| Landed per day on `dev-next` | about 91 commits, 45 tickets; busiest hour 20 tickets, median 3 |
| Finished until landed | at once for 273 of 502 commits; the rest 5 min (median), 24 min (worst tenth) |
| Push to `experimental` | every 58 min, about 5 tickets each (medians) |
| Runs that finished on `experimental` since 19 December | 66, all red; 8 more were cancelled |
| Why they were red | 45 only static errors or structural tests; 9 only command timing; 4 a time limit; 4 a behaviour test; 4 other |
| Tickets that bring a new static error | 14% in the week to 15 December, then 22%, now 25% |
| New static errors since 12 December | 667. COH001 180 (139 in tests), TEST001 88, DOC007 61, COV001 60, COH002 29. 90% from a rule that did not change in that push, 81% in a file the push changed |
| Tickets that broke a behaviour test | 4 of 447. Only 1 of the 4 showed in the tests of the changed crate itself |
| Until the jobs are done | Linux 20 min, Windows 42, `ci required` 43, dev binaries 80 |
| Test step | Linux 2 to 4 min compiling, 9 to 12 running; each Windows part 5 to 13 compiling, about 9 running |
| Self-check with an optimised program | cache filled: 34, 43, 51 s; empty: 389, 530, 622 s; 2.65 GB of memory |
| Tests that a change reaches (median) | one commit 14%, one push 75% |
| Build cache | 10.9 GB of 10 GB; 84 to 96% of requests hit when runs follow closely, 2 to 6% on `main` |
| Commits that only keep things in step | 356 of 1,366: 157 repairs, 125 acks, 74 generated files |
| What the 724 tickets would need in order to close | landed 23%, attested 44%, measured 33%; 222 were bugs |

**One push, as an example.** Run 51144913484 of 22 December held six commits. It was red for four unrelated reasons: a spelling mistake, four self-check errors from one commit, four structural tests, and a time limit on Windows.
No behaviour was broken. The repair landed 87 minutes later. Quick checks would have shown the first three reasons to their builders within minutes.

**The structural tests that have failed (FN06).** 27 tests in ten crates:

| Crate | Tests |
|---|---|
| frob-cli | tutorial, docs_rule_ids, remedies, docs_drift, verb_table_drift, shared_verbs, table of explain_cmd |
| frob-docgen | verb_admission, root schemas, generate::committed_*, profile_coverage |
| gob-rules | family_owners, facility_reuse, text_scan_needs |
| gob-dev | rule_pages, layering |
| frob-ledger, gob-exec, gob-packs, gob-path, grimble, grimble-arch | persisted_paths; proc001_self; core_effects version; confinement; table of explain_cmd; dup_min_tokens |

## What others do

Seven agents searched, four others opened every page and checked the speaker and the sentence. Of 41 claims 24 hold as they stood, 16 had to be corrected, 1 was wrong. Only what survived is here, in the corrected form.
**Strong** means a system the author runs, or a reviewed study. **Usable** means the author sells something that fits the advice, or nobody has checked it.

**Test before the merge, or after it**

| Who | What they say | Trust |
|---|---|---|
| [Google](https://abseil.io/resources/swe-book/html/ch23.html), 2020 | Before the merge only fast, reliable tests. What passes them passes the rest in over 95% of cases. The rest runs afterwards, in batches. One named person watches; rolling back beats repairing | strong |
| [Google](https://huang.isis.vanderbilt.edu/cs8395-f23/paper/google-testing-icse-seip-17.pdf), 2017 | One full test point about every 45 minutes instead of one per commit. Of 5.5 million tests, 63 thousand ever failed | strong |
| [Facebook](https://arxiv.org/pdf/1810.05286), 2018 | Under a third of the tests a change can reach still reports 99.9% of the faulty changes. Everything runs on the main branch every few hours | strong |
| [GitHub](https://blog.github.com/engineering/infrastructure/making-github-ci-workflow-3x-faster/), 2020 | Two slow suites no longer block the merge. A failure opens an issue with the author's name; after 72 hours no more deploys. 45 minutes became 15 | usable |
| [Gas City](https://blog.gascity.com/posts/rush-hour-in-gas-city/), 2026 | 25 minutes became 4.5 by moving tests behind the merge and reshaping them | usable, sells this |
| [Cursor](https://cursor.com/blog/self-driving-codebases), 2026 | Hundreds of agents: the agent that merged for all became the bottleneck and was removed. A small, steady error rate is accepted | usable, sells this |
| [OpenClaw](https://github.com/openclaw/openclaw), read December 2026 | 46 of 2,159 scheduled full runs were green, 5 of the last 100. Its rules describe the repair, but no owner and no deadline | strong, as a warning |
| Against: [Crawshaw](https://blog.exe.dev/replace-your-ci) (Tailscale) | Run every test before the merge, on strong machines | usable, sells machines |
| Against: [Majors](https://charity.wtf/2021/02/19/how-much-is-your-fear-costing-you/) (Honeycomb) | One merge, one deploy, within 15 minutes. Batches cost a day of searching | strong, opinion |

**Batches, queues and finding the guilty change**

| Who | What they say | Trust |
|---|---|---|
| [Rust](https://forge.rust-lang.org/release/rollups.html) | A run takes 2 to 3 hours, about ten merges a day; small changes are bundled by hand. A failing one is taken out and the bundle starts again | strong |
| [Rigby, Shang and others](https://ece.uwaterloo.ca/~wshang/pubs/Armin_FSE_2019.pdf), 2019 | With flaky tests, batches save 7 to 41% and the best size is only 2 to 4 | strong, simulation |
| [Fallahzadeh and others](https://arxiv.org/pdf/2308.13129), 2023 | Testing everything that waits together needs up to 91% fewer machines on Chrome, 29% fewer at Ericsson | strong, simulation |
| [Aldridge](https://ar5iv.labs.arxiv.org/html/1902.06002), 2019 | If more than 38% of the items are bad, testing one by one is best | strong, proof |
| [Henderson](https://hackthology.com/pdfs/icst-2024.pdf) (Google), 2024 | The automatic search names the right change in 77% of cases | strong |
| [Henderson](https://hackthology.com/pdfs/icst-2023.pdf) (Google), 2023 | About 40% of 13,600 breakages had no guilty change at all: flaky tests | strong |
| [Chromium](https://chromium.googlesource.com/chromium/src/+/main/docs/infra/cq.md) | Retry the failing part, then run it without the change, before blaming anybody | strong |
| [Uber](https://blog.acolyer.org/2019/04/18/keeping-master-green-at-scale/), 2019 | Before their queue, the main branch of the iOS app was green 52% of the time | strong |

**Many agents at once**

| Who | What they say | Trust |
|---|---|---|
| [Bun port](https://bun.com/blog/bun-in-rust), 2026 | About 64 agents in 4 worktrees, told not to run cargo; one `cargo check` per crate for all, errors into files; two or more hostile reviewers. 6,502 commits in 11 days, 19 known regressions, about $165,000 | strong; Bun belongs to Anthropic |
| [Carlini](https://www.anthropic.com/engineering/building-c-compiler) (Anthropic), 2026 | Print little, run a 1 to 10% sample while working. Stricter CI came late, and until then new work kept breaking old | strong, shows his employer's model |
| [Stripe](https://stripe.dev/blog/minions-stripes-one-shot-end-to-end-coding-agents-part-2), 2026 | Style checks in seconds at the push, at most two CI rounds, then a person. A person reviews each of 1,300 merges a week | usable |
| [Huntley](https://ghuntley.com/ralph/), 2025 | Many helpers for reading and writing, one for the Rust build and tests | usable |
| [Zed](https://raw.githubusercontent.com/zed-industries/zed/main/.github/workflows/run_tests.yml) | Before the merge: the changed crates and what depends on them. A change to the toolchain, the root Cargo files or CI runs everything | strong |
| [Beck](https://newsletter.kentbeck.com/p/augmented-coding-beyond-the-vibes), 2025 | Disabled or deleted tests are the sign that an agent cheats | strong, experience |

**What speed costs**

| Who | What they say | Trust |
|---|---|---|
| [He and others](https://arxiv.org/html/2511.04427v3) (Carnegie Mellon), 2026 | 806 projects that took up an agent tool: far more code in the first month, then back to normal. Warnings rose 30% and complexity 42%; 9% of that is left when size is taken out | strong |
| [Xia, Miller and others](https://arxiv.org/html/2607.09902), 2026 | 4.0% of lines by agents were touched by a bug repair within 180 days, 2.7% of lines by people | usable |
| [Meta](https://mockus.us/papers/UnfreezeMeta.pdf) | Holding back only the riskiest 16% of changes: 42% more landed and half the outages, compared with a freeze the year before | strong, before and after |
| [DORA](https://dora.dev/capabilities/streamlining-change-approval/) | Approval by people outside the team slows work, and nothing shows that it makes it safer | strong |
| [Ehsani and others](https://arxiv.org/html/2601.15195v1), 2026 | 23% of 600 agent changes that were not merged were duplicates of something else | usable |

**Thrown out.** That the Rust project nearly doubled its merges by removing duplicate builds: the gain came from a whole set of changes. Everything that had only a talk title, a vendor page or a second-hand summary behind it.

## How the decisions were tested

- **Debate.** Two pairs of agents argued for "fast" and for "safe", then answered each other. How sure each side was at the end, out of 100:

  | Question | Fast | Safe | Decided |
  |---|---|---|---|
  | Land after quick checks, on exactly the commit that lands? | 70 | 25 | yes (FL1, FL4) |
  | Go on landing while red, under a limit? | 65 | 40 | yes (FL7), and the owner agreed |
  | Close tickets on the results of CI? | 78 | 12 | yes (FL6) |
  | Build on GitHub instead of the PC? | 65 | 65 | yes, with `cargo check` left on the PC (FL2) |
  | Does every new error stop its own ticket? | 30 | 75 | yes: here the safe side won (FL8) |
  | May builders run `cargo check` and their own tests? | 35 | 55 | yes, with a trial of 20 against 20 tickets (FL2) |

- **Words.** Six readers who knew nothing about the project read three versions of the status block; three others named the same things themselves. "Window" and "gate" were understood worst (35 of 100 sure), "untested limit" better (59).
  No version explained itself, so each line now also says what it allows: "you may build on them", "at 24 only repairs and reverts land". "Structural tests", "untested limit" and "pinned checker" were also words the readers chose.

## What GitHub's documentation says

| Rule | Where |
|---|---|
| Public repositories use the standard machines for free (4 cores, 16 GB) | [machines](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions) |
| 20 jobs at once on a free account, 40 on Pro, 5 on macOS; 10 GB of cache, entries go after 7 days without use | [limits](https://docs.github.com/en/actions/reference/limits), [cache](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching) |
| One run and one waiting run per group; a newer one takes the waiting place | [concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency) |
| A push with the run's own token starts no other run; a run by hand needs the file on the default branch | [triggers](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow), [events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows) |
| A run's own token cannot push a commit that changes a workflow file | seen here: `ci.yml`, step "Move the dev tag" |
| An artifact cannot be changed after the upload, and a run writes only its own; it loses file rights | [upload-artifact](https://github.com/actions/upload-artifact#readme) |
| The merge queue exists only for repositories of an organization, and only for pull requests | [merge queue](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/merging-a-pull-request-with-a-merge-queue) |

What is not proven stands on the [first page](00-START-HERE.md#what-is-not-proven).
