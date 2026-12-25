---
id: summaries
title: Bind evidence from a stored run summary
status: built
next: regression | Prove a bug fix with a test
defs: 726dd61c46fcab19
---

Every `frob test run` also writes a run summary at `HEAD`: a manifest of each test that ran with its outcome (pass, fail, skip or flaky), kept in the `[evidence] store` beside the artifacts. `frob test show` prints the summaries of a commit and the tickets with test evidence measured there, and `frob test record --junit PATH` writes one from a junit report (pytest, nextest, vitest, dotnet) without running anything. A tree with uncommitted tracked changes writes none, and says so. Once the work is landed, `frob ticket evidence add TICKET --provider nextest --ref 'test(=ID)' --accepts N --from-summary [OID]` binds the named passing tests from a stored summary without running them; it refuses a summary from before the work (`E-EVIDENCE-SUMMARY-STALE`), a test that did not pass (`E-EVIDENCE-SUMMARY-TEST`), a failed test that may reach the diff (`E-EVIDENCE-SUMMARY-RED`) and a source not in `[pm.evidence] summary_sources` (`E-EVIDENCE-SUMMARY-SOURCE`).

Next, prove a bug fix with a regression test.
