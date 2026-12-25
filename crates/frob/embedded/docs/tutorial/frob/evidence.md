---
id: evidence
title: Record the evidence a land needs
status: built
next: gates | Hold the line on findings
defs: d0ceddaddac4c5d9
---

Evidence is a measured record on the ticket, and `frob land` refuses a ticket without it (E-EVIDENCE-MISSING). The quickest source is `frob test run --base BASE`: it runs only the tests your change reaches and records the passing run on the leased ticket. `--all` runs every test, `--dry-run` reports what would run, and `--record-failures` also records failing runs.

Every run also writes a run summary at `HEAD`: a manifest of each test that ran with its outcome (`pass`, `fail`, `skip` or `flaky`), kept in the `[evidence] store` beside the artifacts. `frob test show` prints the summaries of a commit and the tickets with test evidence measured there, and `frob test record --junit PATH` writes one from a junit report (pytest, nextest, vitest, dotnet) without running anything. A tree with uncommitted tracked changes writes none, and says so. Once the work is landed, `frob ticket evidence add TICKET --provider nextest --ref 'test(=ID)' --accepts N --from-summary [OID]` binds the named passing tests from a stored summary without running them; it refuses a summary from before the work (`E-EVIDENCE-SUMMARY-STALE`), a test that did not pass (`E-EVIDENCE-SUMMARY-TEST`), a failed test that may reach the diff (`E-EVIDENCE-SUMMARY-RED`) and a source not in `[pm.evidence] summary_sources` (`E-EVIDENCE-SUMMARY-SOURCE`).

When a test run is not the right proof, `frob ticket evidence add TICKET --provider NAME` captures it with a provider: nextest, pytest, vitest, jest, dotnet, unity, command, file, attestation or commit. `--ref` names what to run or read, and `--accepts N` offers it for one numbered acceptance criterion of the ticket:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob ticket evidence add notes --provider command --ref "git status" --accepts 1 --text
frob ticket evidence list notes --text
```

`frob ticket evidence list TICKET` shows each record with its effective status, so you can see a record gone stale before the land does. An attestation is a person's statement: it needs a terminal, a listed attester, `--statement TEXT` and at least one `--fact` (an https URL, commit id or ticket handle). An agent cannot attest. For work already on the base branch, `--provider commit --commit SHA` records that a commit naming the ticket (a `Frob-Ticket:` trailer or `ticket ULID` in its message) is on the base; that proves presence, not behaviour, and is shown as the lowest evidence class.

A bug or incident (`[pm.evidence] regression_types`) also needs a regression test, or `frob ticket close` and `frob land` refuse it with `E-DONE-REGRESSION-MISSING`. Write the test, run it, and name it on the record: `frob ticket evidence add TICKET --provider nextest --ref 'test(=ID)' --accepts N --regression-test ID`. The default tier is `fails-before` (`[pm.evidence] regression`): prove the test with `frob test prove TICKET --test ID [--accepts N] [--repeat N]`, which runs it on a throwaway before tree (the tip with the ticket's non-test hunks reversed, in its own worktree that is always removed; your working tree is never touched) and at the tip, then appends the record. A test that passes on the before tree is refused (`E-EVIDENCE-REGRESSION-PASSES-BEFORE`); a ticket with no non-test hunk has no fix to revert (`E-EVIDENCE-REGRESSION-NO-FIX`); when the before tree does not build, a hunk does not revert or the test is absent there, `regression_fallback = "added"` (the default) records tier `added` with the outcome kept. With tier `added` (`[pm.evidence] regression = "added"`, or the fallback) the test must be one the run executed and the ticket's own diff must add or change it (`E-EVIDENCE-REGRESSION-NOT-IN-DIFF`); a test that already existed proves nothing the ticket did. Where no automated test is feasible, `frob ticket close TICKET --outcome fixed --no-regression KIND --reason TEXT` waives it (KIND is ci, infra, docs, flaky, environment, external or not-reproducible) and records an evidence-bypass event with scope regression; `frob land` takes the same flags. `--no-evidence` does not waive this rule.

A bug, incident or security ticket (`[pm.evidence] waiver_review`) closes under `--no-regression` or `--no-evidence` only after a reviewer agent judged that waiver: `frob ticket evidence waive TICKET --scope regression --kind KIND --reason TEXT --review` (`--scope evidence` for `--no-evidence`, with no `--kind`). The reviewer is listed in `[evidence] reviewer_agents` at the base ref and did not write the change; it answers whether the kind is right, whether what was done instead is cited and whether a cheaper honest fix exists. Use the same `--reason` at the close; a thin reason is `E-EVIDENCE-WAIVER-REASON`, and a waiver nobody reviewed is `E-DONE-WAIVER-UNREVIEWED`. You cannot approve your own waiver.

fails closed: a failing run is not recorded as proof, a ticket with no evidence does not land, and a statement with no fact is refused. Next, hold the line on findings.
