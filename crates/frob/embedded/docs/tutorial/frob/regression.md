---
id: regression
title: Prove a bug fix with a test
status: built
next: waivers | Waive a rule with a reviewed reason
defs: 875c6cf08dc3bd6e
---

A bug or incident (`[pm.evidence] regression_types`) also needs a regression test, or `frob ticket close` and `frob land` refuse it with `E-DONE-REGRESSION-MISSING`. Write the test, run it, and name it on the record: `frob ticket evidence add TICKET --provider nextest --ref 'test(=ID)' --accepts N --regression-test ID`. The default tier is `fails-before` (`[pm.evidence] regression`): prove the test with `frob test prove TICKET --test ID [--accepts N] [--repeat N]`, which runs it on a throwaway before tree (the tip with the ticket's non-test hunks reversed, in its own worktree that is always removed; your working tree is never touched) and at the tip, then appends the record. A test that passes on the before tree is refused (`E-EVIDENCE-REGRESSION-PASSES-BEFORE`); a ticket with no non-test hunk has no fix to revert (`E-EVIDENCE-REGRESSION-NO-FIX`); when the before tree does not build, a hunk does not revert or the test is absent there, regression_fallback (by default the added tier) records tier added with the outcome kept. With tier added (`[pm.evidence] regression`, or the fallback) the test must be one the run executed and the ticket's own diff must add or change it (`E-EVIDENCE-REGRESSION-NOT-IN-DIFF`); a test that already existed proves nothing the ticket did. Where no automated test is feasible, `frob ticket close TICKET --outcome fixed --no-regression KIND --reason TEXT` waives it (KIND is ci, infra, docs, flaky, environment, external or not-reproducible) and records an evidence-bypass event with scope regression; `frob land` takes the same flags. `--no-evidence` does not waive this rule.

Next, waive a rule with a reviewed reason.
